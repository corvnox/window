// SPDX-License-Identifier: GPL-3.0-or-later

use std::error::Error;
use std::rc::Rc;
use std::time::{Duration, Instant};

use corvnox_platform::{PtySize, SpawnSpec};
use corvnox_render::{CellMetrics, SoftwareRenderer};

use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::ModifiersState;
use winit::window::{Window, WindowId};

use crate::clipboard::{self, ClipboardAction, ClipboardShortcut};
use crate::context_menu::{ContextMenu, MenuAction};
use crate::display::{Display, Overlays};
use crate::keyboard;
use crate::scrollbar::{SCROLLBAR_WIDTH, Scrollbar};
use crate::selection::SelectionState;
use crate::session_bridge::SessionBridge;
use crate::viewport::Viewport;

struct Desktop {
    window: Rc<Window>,
    display: Display,
    session: SessionBridge,
    renderer: SoftwareRenderer,
    font: Option<crate::font::ScalableFont>,
    grid: (u16, u16),
    modifiers: ModifiersState,
    paste_shortcut: ClipboardShortcut,
    selection: SelectionState,
    viewport: Viewport,
    clipboard: Option<arboard::Clipboard>,
    clipboard_config: crate::config::ClipboardConfig,
    menu: Option<ContextMenu>,
    pointer: Option<winit::dpi::PhysicalPosition<f64>>,
    menu_escape_captured: bool,
    scrollbar_enabled: bool,
    scrollbar_drag: Option<(f64, f64)>,
}

impl Desktop {
    fn new(
        event_loop: &ActiveEventLoop,
        config: &crate::config::Config,
    ) -> Result<Self, Box<dyn Error>> {
        let (metrics, font) = crate::font::ScalableFont::load(&config.font)?;
        let attributes = Window::default_attributes()
            .with_title(&config.window.title)
            .with_inner_size(LogicalSize::new(config.window.width, config.window.height))
            .with_min_inner_size(LogicalSize::new(480, 300))
            .with_resizable(true);

        let window = Rc::new(event_loop.create_window(attributes)?);
        let display = Display::new(Rc::clone(&window))?;

        let grid = grid_size(window.inner_size(), metrics, config.window.scrollbar);

        let shell = std::env::var("SHELL")
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "/bin/sh".into());

        let spec = SpawnSpec::new(shell.as_str())
            .arg("-i")
            .env("TERM", "xterm-256color")
            .size(PtySize::new(grid.1, grid.0));

        let session = SessionBridge::spawn_with_colors(spec, config.theme.colors())?;

        window.request_redraw();

        Ok(Self {
            window,
            display,
            session,
            renderer: SoftwareRenderer::new(metrics),
            font,
            grid,
            modifiers: ModifiersState::empty(),
            paste_shortcut: ClipboardShortcut::default(),
            selection: SelectionState::default(),
            viewport: Viewport::default(),
            clipboard: None,
            clipboard_config: config.clipboard.with_env_overrides(),
            menu: None,
            pointer: None,
            menu_escape_captured: false,
            scrollbar_enabled: config.window.scrollbar,
            scrollbar_drag: None,
        })
    }

    fn resize(&mut self, size: PhysicalSize<u32>) -> Result<(), Box<dyn Error>> {
        self.close_menu();
        self.stop_scrollbar_drag();
        self.pointer = None;
        if size.width == 0 || size.height == 0 {
            return Ok(());
        }

        self.selection.clear();
        self.viewport.reset();
        let grid = grid_size(size, self.renderer.metrics(), self.scrollbar_enabled);

        if grid != self.grid {
            self.session.resize(grid.0, grid.1)?;
            self.grid = grid;
        }

        self.window.request_redraw();
        Ok(())
    }

    fn draw(&mut self) -> Result<(), Box<dyn Error>> {
        let size = self.window.inner_size();

        if size.width == 0 || size.height == 0 {
            return Ok(());
        }

        let terminal = self.session.pane().terminal();
        let frame = match self.font.as_mut() {
            Some(font) => {
                self.renderer
                    .render_viewport_with_font(terminal, self.viewport.offset(), font)?
            }
            None => self
                .renderer
                .render_viewport(terminal, self.viewport.offset())?,
        };

        let scrollbar = self.scrollbar().map(|bar| {
            (
                bar,
                self.session.pane().terminal().screen().cursor_color(),
                self.scrollbar_drag.is_some(),
            )
        });

        self.window.pre_present_notify();
        self.display.present(
            &frame,
            size,
            self.session.pane().terminal().screen().default_bg(),
            Overlays {
                selection: self
                    .selection
                    .range()
                    .map(|range| (range, self.renderer.metrics(), usize::from(self.grid.0))),
                scrollbar,
                menu: self.menu.as_ref(),
                font: self
                    .font
                    .as_mut()
                    .map(|font| font as &mut dyn corvnox_render::GlyphRasterizer),
            },
        )?;

        Ok(())
    }

    fn scrollbar(&self) -> Option<Scrollbar> {
        if !self.scrollbar_enabled {
            return None;
        }

        let screen = self.session.pane().terminal().screen();

        Scrollbar::new(
            self.window.inner_size(),
            screen.size().rows,
            screen.clamp_viewport_offset(usize::MAX),
            self.viewport.offset(),
        )
    }

    fn scroll_to(&mut self, offset: usize) {
        let limit = self
            .session
            .pane()
            .terminal()
            .screen()
            .clamp_viewport_offset(usize::MAX);

        if self.viewport.set_offset(offset, limit) {
            self.selection.clear();
            self.window.request_redraw();
        }
    }

    fn stop_scrollbar_drag(&mut self) -> bool {
        if self.scrollbar_drag.take().is_some() {
            self.window.request_redraw();
            true
        } else {
            false
        }
    }

    fn close_menu(&mut self) -> bool {
        if self.menu.take().is_some() {
            self.window.request_redraw();
            true
        } else {
            false
        }
    }

    fn open_menu(&mut self) {
        self.selection.stop_drag();
        let screen = self.session.pane().terminal().screen();

        self.menu = self.pointer.and_then(|position| {
            ContextMenu::new(
                position,
                self.window.inner_size(),
                self.renderer.metrics(),
                self.selection.range().is_some(),
                (
                    screen.default_bg(),
                    screen.default_fg(),
                    screen.cursor_color(),
                ),
            )
        });

        self.window.request_redraw();
    }

    fn menu_click(&mut self) {
        let Some(menu) = self.menu.take() else {
            return;
        };

        self.window.request_redraw();

        match self.pointer.and_then(|point| menu.action_at(point)) {
            Some(MenuAction::Copy) => self.copy_selection(),
            Some(MenuAction::Paste) => self.paste_from_clipboard(),
            Some(MenuAction::SelectScreen) => {
                self.selection.select_screen(
                    self.session.pane().terminal().screen(),
                    self.viewport.offset(),
                );

                if self.clipboard_config.copy_on_select {
                    self.copy_selection();
                }
            }
            None => {}
        }
    }

    fn return_live(&mut self) {
        self.stop_scrollbar_drag();
        let moved = self.viewport.reset();
        let cleared = self.selection.clear();

        if moved || cleared {
            self.window.request_redraw();
        }
    }

    fn paste_from_clipboard(&mut self) {
        if let Some(text) = clipboard::read_text() {
            self.return_live();

            if self.session.send_paste(&text).is_err() {
                eprintln!("Corvnox: paste rejected by session");
            }
        }
    }

    fn copy_selection(&mut self) {
        let Some(selection) = self.selection.range() else {
            return;
        };

        let text = selection.text(self.session.pane().terminal().screen());

        if text.is_empty() {
            return;
        }

        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }

        if let Some(clipboard) = self.clipboard.as_mut()
            && clipboard.set_text(text).is_ok()
        {
            return;
        }

        eprintln!("Corvnox: clipboard write unavailable");
    }

    fn pump(&mut self) -> Result<bool, Box<dyn Error>> {
        let old_history = self.session.pane().terminal().screen().scrollback_len();
        let report = self.session.pump()?;

        if report.output_bytes > 0 {
            self.close_menu();
            self.selection.clear();

            let screen = self.session.pane().terminal().screen();
            self.viewport.update_output(
                old_history,
                screen.scrollback_len(),
                screen.clamp_viewport_offset(usize::MAX),
            );

            if self.scrollbar_drag.is_some() && self.scrollbar().is_none() {
                self.stop_scrollbar_drag();
            }

            self.window.request_redraw();
        }

        Ok(report.eof && report.exit.is_some())
    }
}

fn grid_size(size: PhysicalSize<u32>, metrics: CellMetrics, scrollbar: bool) -> (u16, u16) {
    let padding = metrics.padding().saturating_mul(2);
    let gutter = if scrollbar { SCROLLBAR_WIDTH } else { 0 };
    let width = size.width.saturating_sub(padding).saturating_sub(gutter);
    let height = size.height.saturating_sub(padding);
    let cols = (width / metrics.cell_width()).clamp(1, 256);
    let rows = (height / metrics.cell_height()).clamp(1, 128);
    (cols as u16, rows as u16)
}

#[derive(Default)]
struct DesktopApp {
    config: crate::config::Config,
    desktop: Option<Desktop>,
    error: Option<Box<dyn Error>>,
}

impl DesktopApp {
    fn fail(&mut self, event_loop: &ActiveEventLoop, error: Box<dyn Error>) {
        self.error = Some(error);
        event_loop.exit();
    }
}

impl ApplicationHandler for DesktopApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.desktop.is_some() {
            return;
        }

        match Desktop::new(event_loop, &self.config) {
            Ok(desktop) => self.desktop = Some(desktop),
            Err(error) => self.fail(event_loop, error),
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(desktop) = self.desktop.as_mut() else {
            return;
        };

        if desktop.window.id() != window_id {
            return;
        }

        let result = match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
                Ok(())
            }

            WindowEvent::Resized(size) => desktop.resize(size),

            WindowEvent::RedrawRequested => desktop.draw(),

            WindowEvent::ModifiersChanged(modifiers) => {
                desktop.modifiers = modifiers.state();
                Ok(())
            }

            WindowEvent::Focused(false) => {
                desktop.modifiers = ModifiersState::empty();
                desktop.selection.stop_drag();
                desktop.pointer = None;
                desktop.menu_escape_captured = false;
                desktop.close_menu();
                desktop.stop_scrollbar_drag();
                Ok(())
            }

            WindowEvent::MouseInput {
                state: winit::event::ElementState::Pressed,
                button: winit::event::MouseButton::Right,
                ..
            } => {
                desktop.stop_scrollbar_drag();

                if desktop.clipboard_config.right_click_paste {
                    desktop.close_menu();
                    desktop.paste_from_clipboard();
                } else {
                    desktop.open_menu();
                }

                Ok(())
            }

            WindowEvent::MouseWheel { delta, .. } => {
                desktop.close_menu();
                desktop.stop_scrollbar_drag();
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => f64::from(y) * 3.0,
                    MouseScrollDelta::PixelDelta(position) => {
                        position.y / f64::from(desktop.renderer.metrics().cell_height())
                    }
                };

                let limit = desktop
                    .session
                    .pane()
                    .terminal()
                    .screen()
                    .clamp_viewport_offset(usize::MAX);

                if desktop.viewport.scroll(lines, limit) {
                    desktop.selection.clear();
                    desktop.window.request_redraw();
                }
                Ok(())
            }

            WindowEvent::CursorMoved { position, .. } => {
                desktop.pointer = Some(position);

                if let Some((grab, last_y)) = desktop.scrollbar_drag {
                    if position.y.round() != last_y.round() {
                        desktop.scrollbar_drag = Some((grab, position.y));

                        if let Some(offset) = desktop
                            .scrollbar()
                            .and_then(|bar| bar.offset_at(position.y, grab))
                        {
                            desktop.scroll_to(offset);
                        } else {
                            desktop.stop_scrollbar_drag();
                        }
                    }

                    return;
                }

                if let Some(menu) = desktop.menu.as_mut()
                    && menu.hover(Some(position))
                {
                    desktop.window.request_redraw();
                }
                if desktop.selection.moved(
                    position,
                    desktop.renderer.metrics(),
                    desktop.session.pane().terminal().screen(),
                    desktop.viewport.offset(),
                ) {
                    desktop.window.request_redraw();
                }
                Ok(())
            }

            WindowEvent::CursorLeft { .. } => {
                desktop.stop_scrollbar_drag();
                desktop.selection.stop_drag();
                desktop.pointer = None;

                if let Some(menu) = desktop.menu.as_mut()
                    && menu.hover(None)
                {
                    desktop.window.request_redraw();
                }
                Ok(())
            }

            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if desktop.menu.is_some() {
                    desktop.menu_click();
                    return;
                }

                if let Some(point) = desktop.pointer
                    && let Some((grab, offset)) =
                        desktop.scrollbar().and_then(|bar| bar.begin_drag(point))
                {
                    desktop.selection.stop_drag();
                    desktop.selection.clear();
                    desktop.scrollbar_drag = Some((grab, point.y));

                    if let Some(offset) = offset {
                        desktop.scroll_to(offset);
                    }

                    desktop.window.request_redraw();
                    return;
                }

                if desktop.selection.press(
                    desktop.renderer.metrics(),
                    desktop.session.pane().terminal().screen(),
                ) {
                    desktop.window.request_redraw();
                }
                Ok(())
            }

            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                if desktop.stop_scrollbar_drag() {
                    return;
                }

                if desktop.selection.release() && desktop.clipboard_config.copy_on_select {
                    desktop.copy_selection();
                }
                Ok(())
            }

            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                if !keyboard::accept_native(event.state, is_synthetic) {
                    return;
                }

                if event.physical_key
                    == winit::keyboard::PhysicalKey::Code(winit::keyboard::KeyCode::Escape)
                {
                    if desktop.menu_escape_captured {
                        if event.state == ElementState::Released {
                            desktop.menu_escape_captured = false;
                        }
                        return;
                    }

                    if event.state == ElementState::Pressed && desktop.close_menu() {
                        desktop.menu_escape_captured = true;
                        return;
                    }
                }

                if event.state == ElementState::Pressed {
                    desktop.close_menu();
                    desktop.stop_scrollbar_drag();
                }

                match desktop.paste_shortcut.handle(
                    event.physical_key,
                    &event.logical_key,
                    event.state,
                    event.repeat,
                    desktop.modifiers,
                ) {
                    ClipboardAction::Paste => {
                        desktop.paste_from_clipboard();
                        return;
                    }
                    ClipboardAction::Copy => {
                        desktop.copy_selection();
                        return;
                    }
                    ClipboardAction::Ignore => return,
                    ClipboardAction::Forward => {}
                }

                if let Some(key) = keyboard::translate(&event, desktop.modifiers) {
                    if event.state == ElementState::Pressed {
                        desktop.return_live();
                    }
                    desktop
                        .session
                        .send_key(&key)
                        .map_err(|error| Box::new(error) as Box<dyn Error>)
                } else {
                    Ok(())
                }
            }

            _ => Ok(()),
        };

        if let Err(error) = result {
            self.fail(event_loop, error);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(desktop) = self.desktop.as_mut() else {
            return;
        };

        match desktop.pump() {
            Ok(true) => event_loop.exit(),
            Ok(false) => {
                event_loop.set_control_flow(ControlFlow::WaitUntil(
                    Instant::now() + Duration::from_millis(16),
                ));
            }
            Err(error) => self.fail(event_loop, error),
        }
    }
}

pub(crate) fn run() -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = DesktopApp {
        config: crate::config::Config::load()?,
        ..DesktopApp::default()
    };
    event_loop.run_app(&mut app)?;

    if let Some(error) = app.error {
        return Err(error);
    }

    Ok(())
}

#[cfg(test)]
mod grid_tests {
    use super::*;

    #[test]
    fn grid_respects_padding() {
        let metrics = CellMetrics::new(10, 20, 12).unwrap();
        assert_eq!(
            grid_size(PhysicalSize::new(480, 300), metrics, false),
            (45, 13)
        );
    }

    #[test]
    fn grid_reserves_scrollbar_gutter() {
        let metrics = CellMetrics::new(10, 20, 12).unwrap();
        assert_eq!(
            grid_size(PhysicalSize::new(480, 300), metrics, true),
            (44, 13),
        );
    }

    #[test]
    fn grid_preserves_minimum_size() {
        assert_eq!(
            grid_size(PhysicalSize::new(1, 1), CellMetrics::DEFAULT, true),
            (1, 1)
        );
    }
}
