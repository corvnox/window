// SPDX-License-Identifier: GPL-3.0-or-later

//! winit application lifecycle and event routing.

mod state;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, Ime, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::ModifiersState;
use winit::window::{Window, WindowId};

use crate::config::{self, ConfigReloader, ConfigWatcher, ReloadEvent, TitlebarMode, WindowConfig};
use crate::error::WindowError;
use crate::gpu::{
    GpuPresenter, MaterialState, glass_for_config, material_request, window_needs_transparency,
};
use crate::input::{
    Action, MouseGrid, map_cursor_moved, map_key_event, map_mouse_input, map_mouse_wheel,
    overlay_key, resolve, vertical_wheel_lines,
};
use crate::session_bridge::SessionBridge;
use crate::ui::ChromeGeometry;

pub use state::AppState;

/// Poll interval for the TOML configuration live reload watcher.
const RELOAD_INTERVAL: Duration = Duration::from_millis(500);

/// Short pump interval used while PTY/input activity is recent.
const FAST_POLL_INTERVAL: Duration = Duration::from_millis(8);

/// Startup options for the desktop host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppOptions {
    /// Initialize window/GPU/PTY, render a frame, and exit for smoke verification.
    pub smoke: bool,
    /// Explicit config path; uses the default path when `None`.
    pub config: Option<PathBuf>,
}

/// Runs the desktop event loop until the window closes.
pub fn run(options: AppOptions) -> Result<(), WindowError> {
    let config_path = options.config.clone().or_else(config::default_path);
    let config = config::load(config_path.as_deref())
        .map_err(|error| WindowError::Config(error.to_string()))?;
    let mut watcher = match &config_path {
        Some(path) => ConfigWatcher::new_at(path),
        None => ConfigWatcher::new(),
    };
    // Prime the fingerprint against the startup config so the first periodic
    // poll only reports real changes.
    let _ = watcher.poll();
    let reloader = ConfigReloader::new(watcher, config.clone());
    let event_loop = EventLoop::new().map_err(|error| WindowError::Winit(error.to_string()))?;
    let display = event_loop.owned_display_handle();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
        Box::new(display),
    ));
    let mut app = Application {
        options,
        config_path,
        config,
        instance,
        state: None,
        modifiers: ModifiersState::empty(),
        failure: None,
        reloader,
        next_reload: Instant::now() + RELOAD_INTERVAL,
    };
    event_loop
        .run_app(&mut app)
        .map_err(|error| WindowError::Winit(error.to_string()))?;
    if let Some(error) = app.failure {
        return Err(error);
    }
    Ok(())
}

struct Application {
    options: AppOptions,
    config_path: Option<PathBuf>,
    config: WindowConfig,
    instance: wgpu::Instance,
    state: Option<AppState>,
    modifiers: ModifiersState,
    failure: Option<WindowError>,
    reloader: ConfigReloader,
    next_reload: Instant,
}

impl Application {
    fn fail(&mut self, event_loop: &ActiveEventLoop, error: WindowError) {
        self.failure = Some(error);
        event_loop.exit();
    }
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }
        let (width, height) = self.config.initial_size();
        let decorations = self.config.titlebar_mode == TitlebarMode::Native;
        let material = material_request(&self.config);
        let preview = corvnox_platform::window_material::resolve_material(
            material,
            crate::hosts::platform_info(),
        );
        let transparent = window_needs_transparency(&self.config, preview);
        let attributes = Window::default_attributes()
            .with_title(self.config.title.clone())
            .with_inner_size(LogicalSize::new(
                f64::from(width.max(1)),
                f64::from(height.max(1)),
            ))
            .with_decorations(decorations)
            .with_transparent(transparent);
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                self.fail(event_loop, WindowError::Winit(error.to_string()));
                return;
            }
        };
        let resolution = crate::hosts::apply_window_material(window.as_ref(), material);
        let glass = glass_for_config(&self.config, resolution);
        let scale = window.scale_factor();
        let skins = state::load_skins();
        let (metrics, _) = state::metrics_and_glyphs(&self.config, scale, 0);
        let chrome = ChromeGeometry::from_config_with_registry(
            &self.config.ui,
            self.config.titlebar_mode,
            scale,
            &skins,
        );
        let size = window.inner_size();
        let content = chrome.content_rect(size.width, size.height);
        let inset = chrome
            .pane_gap
            .saturating_add(chrome.pane_border)
            .saturating_add(metrics.padding());
        let cols = ((content.width.saturating_sub(inset.saturating_mul(2))) / metrics.cell_width())
            .max(1) as u16;
        let rows = ((content.height.saturating_sub(inset.saturating_mul(2)))
            / metrics.cell_height())
        .max(1) as u16;
        let session = match if self.options.smoke {
            SessionBridge::spawn_command_with_colors(
                cols,
                rows,
                self.config.scrollback_lines,
                "/bin/sh",
                &["-c", "printf 'window-smoke\\n'; sleep 2"],
                self.config.theme.terminal_colors(),
            )
        } else {
            SessionBridge::spawn_with_colors(
                cols,
                rows,
                self.config.scrollback_lines,
                self.config.theme.terminal_colors(),
            )
        } {
            Ok(session) => session,
            Err(error) => {
                self.fail(event_loop, error);
                return;
            }
        };
        let gpu =
            match GpuPresenter::new(Arc::clone(&window), &self.instance, size.width, size.height) {
                Ok(mut gpu) => {
                    gpu.set_background_opacity(self.config.ui.window.opacity);
                    gpu.set_opacity(self.config.opacity);
                    gpu.set_material_state(MaterialState::new(resolution, glass));
                    gpu
                }
                Err(error) => {
                    self.fail(event_loop, error);
                    return;
                }
            };
        let state = match AppState::new_with_registry(
            window,
            session,
            gpu,
            self.config.clone(),
            scale,
            self.options.smoke,
            skins,
        ) {
            Ok(mut state) => {
                state.set_config_path(self.config_path.clone());
                state
            }
            Err(error) => {
                self.fail(event_loop, error);
                return;
            }
        };
        self.state = Some(state);
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now()));
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        if window_id != state.window.id() {
            return;
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Err(error) = state.resize(size.width, size.height) {
                    self.fail(event_loop, error);
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state != ElementState::Pressed {
                    return;
                }
                if state.context_menu_open() {
                    if matches!(
                        &event.logical_key,
                        winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape)
                    ) {
                        state.close_context_menu();
                        return;
                    }
                    state.close_context_menu();
                }
                if state.menu_is_open()
                    && matches!(
                        &event.logical_key,
                        winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape)
                    )
                {
                    state.close_menu();
                    return;
                }
                if state.search_open() {
                    if let Err(error) = state.handle_search_key(
                        &event.logical_key,
                        event.text.as_deref(),
                        self.modifiers,
                    ) {
                        self.fail(event_loop, error);
                    }
                    return;
                }
                if state.overlay_open() {
                    if let Some(action) =
                        resolve(&event.logical_key, event.physical_key, self.modifiers)
                        && matches!(
                            action,
                            Action::TogglePalette | Action::OpenSettings | Action::FindHistory
                        )
                    {
                        if let Err(error) = state.apply_action(action) {
                            self.fail(event_loop, error);
                        }
                        return;
                    }
                    if let Some(key) = overlay_key(&event.logical_key, event.text.as_deref())
                        && let Err(error) = state.handle_overlay_key(key)
                    {
                        self.fail(event_loop, error);
                    }
                    return;
                }
                if !event.repeat
                    && let Some(action) =
                        resolve(&event.logical_key, event.physical_key, self.modifiers)
                {
                    if let Err(error) = state.apply_action(action) {
                        self.fail(event_loop, error);
                    }
                    return;
                }
                if let Some(key) = map_key_event(
                    event.physical_key,
                    &event.logical_key,
                    event.text.as_deref(),
                    event.state,
                    self.modifiers,
                ) && let Err(error) = state.send_key(&key)
                {
                    self.fail(event_loop, error);
                }
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                if state.search_open() {
                    state.search_append(&text);
                    return;
                }
                if state.overlay_open() {
                    return;
                }
                state.close_context_menu();
                if let Err(error) = state.send_ime_commit(&text) {
                    self.fail(event_loop, error);
                }
            }
            WindowEvent::Focused(focused) => {
                if let Err(error) = state.send_focus(focused) {
                    self.fail(event_loop, error);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                state.set_cursor(position);
                if state.update_context_menu_hover(position) {
                    return;
                }
                if state.drag_scrollbar(position) {
                    return;
                }
                if state.menu_is_open() {
                    state.dirty = true;
                    return;
                }
                state.update_titlebar_hover(position);
                if state.overlay_open()
                    || state.titlebar_contains(position)
                    || state.menu_bar_contains(position)
                    || state.tab_bar_contains(position)
                {
                    return;
                }
                let local = pane_local_position(state, position);
                let inside = pointer_in_active_pane(state, position);
                let grid = mouse_grid(state);
                let event = map_cursor_moved(local, self.modifiers, grid);
                if let Err(error) = state.route_mouse(&event, inside) {
                    self.fail(event_loop, error);
                }
            }
            WindowEvent::MouseInput {
                state: button_state,
                button,
                ..
            } => {
                if state.search_open() {
                    if let Err(error) = state.handle_search_mouse(button, button_state) {
                        self.fail(event_loop, error);
                    }
                    return;
                }
                if state.overlay_open() {
                    return;
                }
                if state.context_menu_open() {
                    match state.handle_context_menu_mouse(button, button_state) {
                        Ok(true) => return,
                        Ok(false) => {}
                        Err(error) => {
                            self.fail(event_loop, error);
                            return;
                        }
                    }
                }
                match state.handle_menu_mouse(button, button_state) {
                    Ok(true) => return,
                    Ok(false) => {}
                    Err(error) => {
                        self.fail(event_loop, error);
                        return;
                    }
                }
                if state.handle_titlebar_mouse(button, button_state) {
                    return;
                }
                match state.handle_tab_bar_mouse(button, button_state) {
                    Ok(true) => return,
                    Ok(false) => {}
                    Err(error) => {
                        self.fail(event_loop, error);
                        return;
                    }
                }
                if state.handle_scrollbar_mouse(button, button_state) {
                    return;
                }
                match state.handle_context_menu_mouse(button, button_state) {
                    Ok(true) => return,
                    Ok(false) => {}
                    Err(error) => {
                        self.fail(event_loop, error);
                        return;
                    }
                }
                let position = state.cursor();
                let local = pane_local_position(state, position);
                let inside = pointer_in_active_pane(state, position);
                let grid = mouse_grid(state);
                if let Some(event) =
                    map_mouse_input(button_state, button, self.modifiers, local, grid)
                    && let Err(error) = state.route_mouse(&event, inside)
                {
                    self.fail(event_loop, error);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let position = state.cursor();
                if state.search_open() {
                    let lines = vertical_wheel_lines(&delta);
                    if pointer_in_active_pane(state, position)
                        && lines != 0.0
                        && lines.is_finite()
                        && let Err(error) = state.scroll_viewport_delta(lines)
                    {
                        self.fail(event_loop, error);
                    }
                    // Search owns input; never forward wheel events to the PTY.
                    return;
                }
                if state.context_menu_open() {
                    state.close_context_menu();
                    return;
                }
                if state.overlay_open()
                    || state.titlebar_contains(position)
                    || state.menu_bar_contains(position)
                {
                    return;
                }
                let local = pane_local_position(state, position);
                let inside = pointer_in_active_pane(state, position);
                let lines = vertical_wheel_lines(&delta);
                if lines != 0.0 && lines.is_finite() {
                    match state.scroll_viewport_delta(lines) {
                        Ok(true) => return,
                        Ok(false) => {}
                        Err(error) => {
                            self.fail(event_loop, error);
                            return;
                        }
                    }
                }
                let grid = mouse_grid(state);
                let events = map_mouse_wheel(delta, self.modifiers, local, grid);
                for event in events {
                    if let Err(error) = state.route_mouse(&event, inside) {
                        self.fail(event_loop, error);
                        return;
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = state.render() {
                    self.fail(event_loop, error);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        if let Err(error) = state.pump() {
            self.fail(event_loop, error);
            return;
        }
        if state.dirty || state.frames == 0 {
            state.window.request_redraw();
        }
        let now = Instant::now();
        if now >= self.next_reload {
            self.next_reload = now + RELOAD_INTERVAL;
            match self.reloader.poll() {
                ReloadEvent::Unchanged => {}
                ReloadEvent::Applied(config) => {
                    let unchanged = config == *state.config();
                    self.config = config.clone();
                    if !unchanged && let Err(error) = state.apply_config(config) {
                        self.fail(event_loop, error);
                        return;
                    }
                }
                ReloadEvent::Error {
                    message,
                    first_report,
                } => {
                    if first_report {
                        eprintln!("window: config reload failed: {message}");
                    }
                }
            }
        }
        if state.should_exit || state.smoke_done() {
            event_loop.exit();
            return;
        }
        if state.smoke_timed_out() {
            self.fail(
                event_loop,
                WindowError::Session("window smoke timed out".to_owned()),
            );
            return;
        }
        let now = Instant::now();
        let base_wake = next_wake_deadline(now, self.next_reload, state.recently_active(now));
        let (wake, redraw) = state::next_effects_wake(now, base_wake, state.effects_deadline());
        if redraw {
            state.window.request_redraw();
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(wake));
    }
}

fn next_wake_deadline(now: Instant, next_reload: Instant, active: bool) -> Instant {
    if active {
        let fast = now + FAST_POLL_INTERVAL;
        if fast < next_reload {
            return fast;
        }
    }
    next_reload
}

fn mouse_grid(state: &AppState) -> MouseGrid {
    let (cols, rows) = state.grid_size();
    MouseGrid::new(state.metrics(), cols, rows)
}

fn pane_local_position(state: &AppState, position: PhysicalPosition<f64>) -> PhysicalPosition<f64> {
    match state.active_pane_inner_rect() {
        Some(rect) => PhysicalPosition::new(
            position.x - f64::from(rect.x),
            position.y - f64::from(rect.y),
        ),
        None => position,
    }
}

fn pointer_in_active_pane(state: &AppState, position: PhysicalPosition<f64>) -> bool {
    state
        .active_pane_inner_rect()
        .is_some_and(|rect| rect.contains_point(position.x, position.y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_schedule_is_fast_while_active_and_reload_interval_when_idle() {
        let now = Instant::now();
        let reload = now + Duration::from_millis(500);
        assert_eq!(
            next_wake_deadline(now, reload, true),
            now + FAST_POLL_INTERVAL
        );
        assert_eq!(next_wake_deadline(now, reload, false), reload);
        let soon_reload = now + Duration::from_millis(2);
        assert_eq!(
            next_wake_deadline(now, soon_reload, true),
            soon_reload,
            "an imminent reload deadline is never delayed"
        );
    }
}
