// SPDX-License-Identifier: GPL-3.0-or-later

//! Mutable app state: tabs, split panes, session pumping, input and frames.

mod a11y;
mod config;
mod graphics;
mod ids;
mod input;
mod paint;
mod pane_frame;
mod render;
mod skin;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use corvnox_graphics::GraphicsStore;
use corvnox_input::{KeyEvent, MouseButton as TerminalButton, MouseEvent, MouseEventKind};
use corvnox_kernel::{CoreEvent, Screen};
use corvnox_render::{CellMetrics, SoftwareRenderer, Surface};
use winit::dpi::PhysicalPosition;
use winit::window::{Fullscreen, Window};

use crate::clipboard::Clipboard;
use crate::config::{ModuleId, SkinRegistry, WindowConfig};
use crate::error::WindowError;
use crate::fonts_bridge::WindowGlyphs;
use crate::gpu::GpuPresenter;
use crate::input::Action;
use crate::panes::{Axis, PaneId, PaneLayout, Rect};
use crate::session_bridge::SessionBridge;
use crate::ui::{
    Canvas, ChromeGeometry, OverlayState, ScreenSource, Selection, TitlebarButton, UiFont, UiTheme,
};

pub(crate) use config::metrics_and_glyphs;
pub(crate) use graphics::{handle_kernel_event, new_store};
pub(crate) use skin::load_skins;

struct Tab {
    layout: PaneLayout,
    sessions: HashMap<PaneId, SessionBridge>,
    next_pane: u64,
    title: String,
    selection: Selection,
    selection_pane: PaneId,
    surfaces: HashMap<PaneId, Surface>,
    graphics: HashMap<PaneId, GraphicsStore>,
    dirty_panes: HashSet<PaneId>,
    surfaces_dirty: bool,
}

impl Tab {
    fn new(session: SessionBridge, title: String) -> Self {
        let id = PaneId::new(1);
        let mut sessions = HashMap::new();
        sessions.insert(id, session);
        let mut graphics = HashMap::new();
        graphics.insert(id, new_store());
        Self {
            layout: PaneLayout::new(id),
            sessions,
            next_pane: 2,
            title,
            selection: Selection::new(),
            selection_pane: id,
            surfaces: HashMap::new(),
            graphics,
            dirty_panes: HashSet::new(),
            surfaces_dirty: true,
        }
    }

    fn clear_selection(&mut self) {
        if self.selection.normalized().is_some() {
            self.dirty_panes.insert(self.selection_pane);
        }
        self.selection.clear();
        self.selection_pane = self.layout.active();
    }

    fn selection_for(&self, pane: PaneId) -> Selection {
        if self.selection_pane == pane && self.selection.normalized().is_some() {
            self.selection
        } else {
            Selection::new()
        }
    }

    fn active_session(&self) -> Result<&SessionBridge, WindowError> {
        let id = self.layout.active();
        self.sessions
            .get(&id)
            .ok_or_else(|| WindowError::Session(format!("missing pane {id}")))
    }

    fn active_session_mut(&mut self) -> Result<&mut SessionBridge, WindowError> {
        let id = self.layout.active();
        self.sessions
            .get_mut(&id)
            .ok_or_else(|| WindowError::Session(format!("missing pane {id}")))
    }

    fn mark_dirty(&mut self, pane: PaneId) {
        self.dirty_panes.insert(pane);
    }

    fn mark_all_dirty(&mut self) {
        self.surfaces_dirty = true;
        self.dirty_panes.clear();
    }

    fn invalidate_surfaces(&mut self) {
        self.surfaces.clear();
        self.dirty_panes.clear();
        self.surfaces_dirty = true;
    }
}

/// State owned by the running window.
pub struct AppState {
    /// The winit window.
    pub window: Arc<Window>,
    tabs: Vec<Tab>,
    active: usize,
    renderer: SoftwareRenderer,
    gpu: GpuPresenter,
    metrics: CellMetrics,
    zoom: u8,
    scale: f64,
    chrome: ChromeGeometry,
    ui_theme: UiTheme,
    render_theme: corvnox_render::Theme,
    glyphs: Option<WindowGlyphs>,
    scrollback_lines: usize,
    clipboard: Clipboard,
    cursor: PhysicalPosition<f64>,
    config: WindowConfig,
    skins: SkinRegistry,
    overlays: OverlayState,
    titlebar_hover: Option<TitlebarButton>,
    last_titlebar_click: Option<(Instant, PhysicalPosition<f64>)>,
    ui_font: UiFont,
    ui_small: UiFont,
    chrome_canvas: Option<Canvas>,
    chrome_canvas_signature: u64,
    menu_open: Option<usize>,
    /// Whether a new frame should be rendered.
    pub dirty: bool,
    /// Number of frames presented.
    pub frames: u64,
    /// Exit once the shell/child exits.
    pub should_exit: bool,
    fullscreen: bool,
    smoke: bool,
    smoke_started: Instant,
    smoke_seen: bool,
}

impl AppState {
    /// Creates state from the initial tab, window, GPU presenter and config.
    ///
    /// Loads built-in plus user custom skins from the default skins directory.
    pub fn new(
        window: Arc<Window>,
        session: SessionBridge,
        gpu: GpuPresenter,
        config: WindowConfig,
        scale: f64,
        smoke: bool,
    ) -> Result<Self, WindowError> {
        let skins = skin::load_skins();
        Self::new_with_registry(window, session, gpu, config, scale, smoke, skins)
    }

    /// Creates state with a preloaded skin registry (built-ins plus customs).
    pub fn new_with_registry(
        window: Arc<Window>,
        session: SessionBridge,
        gpu: GpuPresenter,
        config: WindowConfig,
        scale: f64,
        smoke: bool,
        skins: SkinRegistry,
    ) -> Result<Self, WindowError> {
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let (metrics, glyphs) = metrics_and_glyphs(&config, scale, 0);
        let chrome = skin::chrome_geometry(&config, scale, &skins);
        let ui_theme = UiTheme::from_config(&config.theme);
        let scrollback_lines = config.scrollback_lines;
        let state = Self {
            window,
            tabs: vec![Tab::new(session, "Tab 1".to_owned())],
            active: 0,
            renderer: SoftwareRenderer::new(metrics),
            gpu,
            metrics,
            zoom: 0,
            scale,
            chrome,
            ui_theme,
            render_theme: ui_theme.render_theme(),
            glyphs,
            scrollback_lines,
            clipboard: Clipboard::new(),
            cursor: PhysicalPosition::new(0.0, 0.0),
            config,
            skins,
            overlays: OverlayState::new(),
            titlebar_hover: None,
            last_titlebar_click: None,
            ui_font: UiFont::system(13.0, scale),
            ui_small: UiFont::system(11.0, scale),
            chrome_canvas: None,
            chrome_canvas_signature: 0,
            menu_open: None,
            dirty: true,
            frames: 0,
            should_exit: false,
            fullscreen: false,
            smoke,
            smoke_started: Instant::now(),
            smoke_seen: false,
        };
        state.refresh_title();
        Ok(state)
    }

    fn active_tab(&self) -> &Tab {
        &self.tabs[self.active]
    }

    fn active_tab_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }

    fn refresh_title(&self) {
        let title = window_title_for(
            &self.config.title,
            self.tabs.len(),
            self.active_tab().title.as_str(),
        );
        self.window.set_title(&title);
    }

    /// Title shown on the window and in the custom titlebar/accessibility tree.
    fn window_title(&self) -> String {
        window_title_for(
            &self.config.title,
            self.tabs.len(),
            self.active_tab().title.as_str(),
        )
    }

    fn resize_all(&mut self, width: u32, height: u32) -> Result<(), WindowError> {
        self.gpu.resize(width, height);
        let metrics = self.metrics;
        let chrome = self.chrome.clone();
        let content = chrome.content_rect(width, height);
        for tab in &mut self.tabs {
            resize_tab(tab, metrics, &chrome, content.width, content.height)?;
        }
        self.dirty = true;
        Ok(())
    }

    /// Handles window resize for PTY, kernel, and swapchain.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), WindowError> {
        self.resize_all(width, height)
    }

    /// Sends a mapped key event to the active pane session.
    pub fn send_key(&mut self, event: &KeyEvent) -> Result<(), WindowError> {
        self.active_tab_mut()
            .active_session_mut()?
            .send_key(event)?;
        self.dirty = true;
        Ok(())
    }

    /// Routes a mouse event to the active pane and updates local selection.
    ///
    /// Returns `true` when the terminal consumed the event through mouse
    /// reporting. When the terminal does not report mouse input, a left press
    /// inside the active pane starts a drag selection, motion while dragging
    /// extends it, and release finishes it.
    pub fn route_mouse(
        &mut self,
        event: &MouseEvent,
        inside_active_pane: bool,
    ) -> Result<bool, WindowError> {
        let (reported, changed) = {
            let tab = self.active_tab_mut();
            let active = tab.layout.active();
            let reported = tab.active_session_mut()?.send_mouse(event)?;
            let mut changed = false;
            if !reported
                && let Some(transition) =
                    selection_transition(event, inside_active_pane, tab.selection.is_active())
            {
                match transition {
                    SelectionTransition::Begin => {
                        tab.selection_pane = active;
                        tab.selection.begin(event.position);
                        changed = true;
                    }
                    SelectionTransition::Update => {
                        tab.selection.update(event.position);
                        changed = true;
                    }
                    SelectionTransition::Finish => {
                        tab.selection.update(event.position);
                        tab.selection.finish();
                        changed = true;
                    }
                    SelectionTransition::Clear => {
                        changed = tab.selection.normalized().is_some() || tab.selection.is_active();
                        if changed {
                            tab.selection_pane = active;
                            tab.selection.clear();
                        }
                    }
                }
            }
            (reported, changed)
        };
        if changed {
            let tab = self.active_tab_mut();
            let active = tab.layout.active();
            let previous = tab.selection_pane;
            tab.mark_dirty(active);
            if previous != active {
                tab.mark_dirty(previous);
            }
            self.dirty = true;
        }
        Ok(reported)
    }

    /// Inner terminal rectangle of the active pane in window pixels.
    #[must_use]
    pub fn active_pane_inner_rect(&self) -> Option<Rect> {
        let size = self.window.inner_size();
        let content = self.chrome.content_rect(size.width, size.height);
        let tab = self.active_tab();
        let active = tab.layout.active();
        let rects = tab.layout.visible_rects(content.width, content.height);
        let (_, layout_rect) = rects.iter().find(|(id, _)| *id == active)?;
        let outer = Rect::new(
            layout_rect.x.saturating_add(content.x),
            layout_rect.y.saturating_add(content.y),
            layout_rect.width,
            layout_rect.height,
        );
        Some(self.chrome.pane_inner_rect(outer, true))
    }

    /// Updates the last cursor position.
    pub fn set_cursor(&mut self, position: PhysicalPosition<f64>) {
        self.cursor = position;
    }

    /// Last cursor position in window coordinates.
    #[must_use]
    pub const fn cursor(&self) -> PhysicalPosition<f64> {
        self.cursor
    }

    /// Sends IME committed text to the active pane session.
    pub fn send_ime_commit(&mut self, text: &str) -> Result<(), WindowError> {
        self.active_tab_mut()
            .active_session_mut()?
            .send_ime_commit(text)?;
        self.dirty = true;
        Ok(())
    }

    /// Sends focus in/out to every pane session.
    pub fn send_focus(&mut self, focused: bool) -> Result<(), WindowError> {
        for tab in &mut self.tabs {
            for session in tab.sessions.values_mut() {
                let _ = session.send_focus(focused)?;
            }
        }
        self.dirty = true;
        Ok(())
    }

    /// Applies a host-level action from a shortcut or the command palette.
    pub fn apply_action(&mut self, action: Action) -> Result<(), WindowError> {
        self.menu_open = None;
        match action {
            Action::Quit => self.should_exit = true,
            Action::NewTab => self.new_tab()?,
            Action::CloseTab => self.close_tab()?,
            Action::NextTab => {
                self.active = (self.active + 1) % self.tabs.len();
                self.refresh_title();
                self.dirty = true;
            }
            Action::PreviousTab => {
                self.active = (self.active + self.tabs.len() - 1) % self.tabs.len();
                self.refresh_title();
                self.dirty = true;
            }
            Action::CopyScreen => self.copy_screen()?,
            Action::PasteClipboard => self.paste_clipboard()?,
            Action::ToggleFullscreen => {
                self.fullscreen = !self.fullscreen;
                self.window.set_fullscreen(if self.fullscreen {
                    Some(Fullscreen::Borderless(None))
                } else {
                    None
                });
            }
            Action::ZoomIn => self.set_zoom(self.zoom.saturating_add(1))?,
            Action::ZoomOut => self.set_zoom(self.zoom.saturating_sub(1))?,
            Action::ZoomReset => self.set_zoom(0)?,
            Action::SplitVertical => self.split(Axis::Horizontal)?,
            Action::SplitHorizontal => self.split(Axis::Vertical)?,
            Action::ClosePane => self.close_pane()?,
            Action::FocusNextPane => {
                let tab = self.active_tab_mut();
                tab.layout.focus_next();
                tab.clear_selection();
                self.dirty = true;
            }
            Action::FocusPreviousPane => {
                let tab = self.active_tab_mut();
                tab.layout.focus_previous();
                tab.clear_selection();
                self.dirty = true;
            }
            Action::TogglePalette => {
                self.overlays.toggle_palette();
                self.dirty = true;
            }
            Action::OpenSettings => {
                let skins = self.skin_names();
                self.overlays
                    .toggle_settings_with_skins(&self.config, &skins);
                self.dirty = true;
            }
            Action::NextSkin => self.cycle_skin(true)?,
            Action::PreviousSkin => self.cycle_skin(false)?,
            Action::ToggleTitlebar => self.toggle_module(ModuleId::Titlebar)?,
            Action::ToggleTabBar => self.toggle_module(ModuleId::TabBar)?,
            Action::ToggleMenuBar => self.toggle_module(ModuleId::MenuBar)?,
            Action::ToggleStatusBar => self.toggle_module(ModuleId::StatusBar)?,
            Action::ToggleSidebar => self.toggle_module(ModuleId::Sidebar)?,
        }
        Ok(())
    }

    fn toggle_module(&mut self, module: ModuleId) -> Result<(), WindowError> {
        let mut config = self.config.clone();
        config.ui.toggle_module(module);
        self.apply_config(config)
    }

    fn new_tab(&mut self) -> Result<(), WindowError> {
        let (cols, rows) = self.active_tab().active_session()?.size();
        let scrollback_lines = self.scrollback_lines;
        let session = SessionBridge::spawn(cols, rows, scrollback_lines)?;
        self.tabs
            .push(Tab::new(session, format!("Tab {}", self.tabs.len() + 1)));
        self.active = self.tabs.len() - 1;
        self.refresh_title();
        self.dirty = true;
        Ok(())
    }

    fn close_tab(&mut self) -> Result<(), WindowError> {
        if self.tabs.len() > 1 {
            self.tabs.remove(self.active);
            self.active = self.active.min(self.tabs.len() - 1);
            self.refresh_title();
            self.dirty = true;
        } else {
            self.should_exit = true;
        }
        Ok(())
    }

    fn split(&mut self, axis: Axis) -> Result<(), WindowError> {
        let size = self.window.inner_size();
        let metrics = self.metrics;
        let chrome = self.chrome.clone();
        let scrollback_lines = self.scrollback_lines;
        let content = chrome.content_rect(size.width, size.height);
        let tab = self.active_tab_mut();
        let active = tab.layout.active();
        let new_id = PaneId::new(tab.next_pane);
        tab.next_pane = tab.next_pane.saturating_add(1);
        tab.layout
            .split(active, new_id, axis, 0.5)
            .map_err(|error| WindowError::Session(error.to_string()))?;
        tab.layout
            .set_active(new_id)
            .map_err(|error| WindowError::Session(error.to_string()))?;
        tab.clear_selection();
        let rects = tab.layout.rects(content.width, content.height);
        let rect = rects
            .iter()
            .find(|(id, _)| *id == new_id)
            .map(|(_, rect)| *rect)
            .ok_or_else(|| WindowError::Session("new pane missing from layout".to_owned()))?;
        let inner = chrome.pane_inner_rect(rect, true);
        let (cols, rows) = grid_for(metrics, inner.width, inner.height);
        let session = SessionBridge::spawn(cols, rows, scrollback_lines)?;
        tab.sessions.insert(new_id, session);
        tab.graphics.insert(new_id, new_store());
        for (id, rect) in rects {
            let inner = chrome.pane_inner_rect(rect, id == tab.layout.active());
            let (cols, rows) = grid_for(metrics, inner.width, inner.height);
            if let Some(session) = tab.sessions.get_mut(&id) {
                session.resize(cols, rows)?;
            }
        }
        tab.mark_all_dirty();
        self.dirty = true;
        Ok(())
    }

    fn close_pane(&mut self) -> Result<(), WindowError> {
        let size = self.window.inner_size();
        let metrics = self.metrics;
        let chrome = self.chrome.clone();
        let content = chrome.content_rect(size.width, size.height);
        let tab = self.active_tab_mut();
        let active = tab.layout.active();
        if let Some(next_active) = tab.layout.close(active) {
            tab.sessions.remove(&active);
            tab.surfaces.remove(&active);
            tab.graphics.remove(&active);
            tab.dirty_panes.remove(&active);
            tab.layout
                .set_active(next_active)
                .map_err(|error| WindowError::Session(error.to_string()))?;
            tab.clear_selection();
            for (id, rect) in tab.layout.rects(content.width, content.height) {
                let inner = chrome.pane_inner_rect(rect, id == tab.layout.active());
                let (cols, rows) = grid_for(metrics, inner.width, inner.height);
                if let Some(session) = tab.sessions.get_mut(&id) {
                    session.resize(cols, rows)?;
                }
            }
            tab.mark_all_dirty();
            self.dirty = true;
            Ok(())
        } else {
            self.close_tab()
        }
    }

    fn copy_screen(&mut self) -> Result<(), WindowError> {
        let tab = self.active_tab();
        let active = tab.layout.active();
        let screen = tab.active_session()?.pane().screen();
        let selection = tab.selection_for(active);
        let text = copy_source_text(&selection, screen);
        self.clipboard
            .copy_text(&text)
            .map_err(|error| WindowError::Io(error.to_string()))
    }

    fn paste_clipboard(&mut self) -> Result<(), WindowError> {
        let text = self
            .clipboard
            .paste_text()
            .map_err(|error| WindowError::Io(error.to_string()))?;
        self.active_tab_mut()
            .active_session_mut()?
            .send_paste(&text)
    }

    fn set_zoom(&mut self, level: u8) -> Result<(), WindowError> {
        let level = level.min(2);
        if level == self.zoom {
            return Ok(());
        }
        self.zoom = level;
        self.rebuild_fonts();
        self.invalidate_all_panes();
        let size = self.window.inner_size();
        self.resize_all(size.width, size.height)
    }

    /// Pumps PTY output through kernel/input for all tabs.
    pub fn pump(&mut self) -> Result<(), WindowError> {
        let single_tab = self.tabs.len() == 1;
        let mut exited_single = false;
        let mut changed = false;
        let cell_width = self.metrics.cell_width();
        let cell_height = self.metrics.cell_height();
        for tab in &mut self.tabs {
            let single_pane = tab.sessions.len() == 1;
            for store in tab.graphics.values_mut() {
                store.set_cell_size(cell_width, cell_height);
            }
            for (id, session) in tab.sessions.iter_mut() {
                let report = session.pump()?;
                if report.output_bytes > 0
                    || report.replies_queued > 0
                    || report.input_bytes_written > 0
                {
                    tab.dirty_panes.insert(*id);
                    changed = true;
                }
                let events = session.pane_mut().take_events();
                let mut graphics_changed = false;
                let mut replies = Vec::new();
                for event in events {
                    match event {
                        CoreEvent::Graphics(event) => {
                            let store = tab.graphics.entry(*id).or_insert_with(new_store);
                            let outcome =
                                handle_kernel_event(store, event, cell_width, cell_height);
                            graphics_changed |= outcome.changed;
                            replies.extend(outcome.replies);
                        }
                        CoreEvent::Scroll { delta_rows } => {
                            let store = tab.graphics.entry(*id).or_insert_with(new_store);
                            graphics_changed |= store.scroll(delta_rows);
                        }
                        _ => {}
                    }
                }
                for reply in replies {
                    session.send_protocol_reply(&reply)?;
                }
                if graphics_changed {
                    tab.dirty_panes.insert(*id);
                    changed = true;
                }
                if single_tab && single_pane && session.pane().is_eof() && report.exit.is_some() {
                    exited_single = true;
                }
            }
        }
        if exited_single && (!self.smoke || self.smoke_seen) {
            self.should_exit = true;
        }
        if self.smoke {
            let seen = {
                let session = self.active_tab().active_session()?;
                let screen = session.pane().screen();
                (0..screen.size().rows).any(|row| screen.row_text(row).contains("window-smoke"))
            };
            if seen {
                self.smoke_seen = true;
            }
        }
        if changed || (self.smoke && self.frames < 2) {
            self.dirty = true;
        }
        Ok(())
    }

    /// Current cell metrics.
    #[must_use]
    pub const fn metrics(&self) -> CellMetrics {
        self.metrics
    }

    /// Current active grid size.
    #[must_use]
    pub fn grid_size(&self) -> (usize, usize) {
        if let Ok(session) = self.active_tab().active_session() {
            let (cols, rows) = session.size();
            (usize::from(cols), usize::from(rows))
        } else {
            (1, 1)
        }
    }

    /// Whether smoke mode has rendered a frame after seeing shell output.
    #[must_use]
    pub fn smoke_done(&self) -> bool {
        self.smoke && self.frames >= 2 && self.smoke_seen
    }

    /// Whether smoke mode exceeded its time budget.
    #[must_use]
    pub fn smoke_timed_out(&self) -> bool {
        self.smoke && self.smoke_started.elapsed() > Duration::from_secs(10)
    }
}

fn window_title_for(base: &str, tab_count: usize, active_title: &str) -> String {
    if tab_count > 1 {
        format!("{base} - {active_title}")
    } else {
        base.to_owned()
    }
}

fn grid_for(metrics: CellMetrics, width: u32, height: u32) -> (u16, u16) {
    let pad = metrics.padding().saturating_mul(2);
    let cols = (width.saturating_sub(pad) / metrics.cell_width()).max(1);
    let rows = (height.saturating_sub(pad) / metrics.cell_height()).max(1);
    (
        cols.min(u16::MAX as u32) as u16,
        rows.min(u16::MAX as u32) as u16,
    )
}

fn resize_tab(
    tab: &mut Tab,
    metrics: CellMetrics,
    chrome: &ChromeGeometry,
    width: u32,
    height: u32,
) -> Result<(), WindowError> {
    let active = tab.layout.active();
    for (id, rect) in tab.layout.rects(width, height) {
        let inner = chrome.pane_inner_rect(rect, id == active);
        let (cols, rows) = grid_for(metrics, inner.width, inner.height);
        if let Some(session) = tab.sessions.get_mut(&id) {
            session.resize(cols, rows)?;
        }
    }
    tab.mark_all_dirty();
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectionTransition {
    Begin,
    Update,
    Finish,
    Clear,
}

fn selection_transition(
    event: &MouseEvent,
    inside_active_pane: bool,
    dragging: bool,
) -> Option<SelectionTransition> {
    let left = event.button == TerminalButton::Left;
    match event.kind {
        MouseEventKind::Press if left && inside_active_pane => Some(SelectionTransition::Begin),
        MouseEventKind::Press if left => Some(SelectionTransition::Clear),
        MouseEventKind::Release if left && dragging => Some(SelectionTransition::Finish),
        MouseEventKind::Motion if dragging => Some(SelectionTransition::Update),
        _ => None,
    }
}

fn copy_source_text(selection: &Selection, screen: &Screen) -> String {
    let source = ScreenSource::new(screen);
    selection
        .text(&source)
        .unwrap_or_else(|| screen_text(screen))
}

fn screen_text(screen: &Screen) -> String {
    let mut text = String::new();
    for row in 0..screen.size().rows {
        if row > 0 {
            text.push('\n');
        }
        text.push_str(screen.row_text(row).trim_end());
    }
    text
}

#[cfg(test)]
mod tests {
    use corvnox_kernel::{Terminal, TerminalConfig};
    use corvnox_types::CellPos;

    use super::*;

    fn mouse(kind: MouseEventKind, button: TerminalButton) -> MouseEvent {
        MouseEvent::new(
            kind,
            button,
            CellPos::new(1, 2),
            corvnox_types::Modifiers::empty(),
        )
    }

    #[test]
    fn selection_transition_tracks_left_drag_only() {
        let left = TerminalButton::Left;
        let press = mouse(MouseEventKind::Press, left);
        let release = mouse(MouseEventKind::Release, left);
        let motion = mouse(MouseEventKind::Motion, TerminalButton::None);
        assert_eq!(
            selection_transition(&press, true, false),
            Some(SelectionTransition::Begin)
        );
        assert_eq!(
            selection_transition(&press, false, false),
            Some(SelectionTransition::Clear)
        );
        assert_eq!(selection_transition(&release, true, false), None);
        assert_eq!(
            selection_transition(&release, true, true),
            Some(SelectionTransition::Finish)
        );
        assert_eq!(selection_transition(&motion, true, false), None);
        assert_eq!(
            selection_transition(&motion, false, true),
            Some(SelectionTransition::Update)
        );
        let right = mouse(MouseEventKind::Press, TerminalButton::Right);
        assert_eq!(selection_transition(&right, true, false), None);
        let wheel = mouse(MouseEventKind::Press, TerminalButton::WheelUp);
        assert_eq!(selection_transition(&wheel, true, false), None);
    }

    #[test]
    fn copy_uses_selection_when_present_and_falls_back_to_screen() {
        let mut terminal = Terminal::new(TerminalConfig::new(12, 2));
        terminal.feed_str("hello world");
        let screen = terminal.screen();
        assert_eq!(copy_source_text(&Selection::new(), screen), "hello world\n");
        let mut selection = Selection::new();
        selection.begin(CellPos::new(0, 6));
        selection.update(CellPos::new(0, 10));
        selection.finish();
        assert_eq!(copy_source_text(&selection, screen), "world");
    }

    #[test]
    fn window_title_includes_active_tab_only_when_multiple_tabs() {
        assert_eq!(window_title_for("Corvnox", 1, "Tab 1"), "Corvnox");
        assert_eq!(window_title_for("Corvnox", 2, "Tab 2"), "Corvnox - Tab 2");
    }
}
