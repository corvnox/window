// SPDX-License-Identifier: GPL-3.0-or-later

//! State owned by the running window.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use corvnox_render::{CellMetrics, SoftwareRenderer};
use winit::dpi::PhysicalPosition;
use winit::window::Window;

use crate::app::state::context_menu::ContextMenuState;
use crate::app::state::effects::CursorTrailTracker;
use crate::app::state::scrollbar::ScrollbarDrag;
use crate::app::state::tab::Tab;
use crate::app::state::workspace::WorkspaceState;
use crate::clipboard::Clipboard;
use crate::config::{SkinRegistry, WindowConfig};
use crate::fonts_bridge::WindowGlyphs;
use crate::gpu::GpuPresenter;
use crate::ui::{
    Canvas, ChromeGeometry, OverlayState, TabColorRules, TitlebarButton, UiFont, UiTheme,
};

/// State owned by the running window.
pub struct AppState {
    /// The winit window.
    pub window: Arc<Window>,
    pub(crate) tabs: Vec<Tab>,
    pub(crate) next_tab_id: u64,
    pub(crate) tab_color_rules: TabColorRules,
    pub(crate) active: usize,
    pub(crate) renderer: SoftwareRenderer,
    pub(crate) gpu: GpuPresenter,
    pub(crate) metrics: CellMetrics,
    pub(crate) zoom: u8,
    pub(crate) scale: f64,
    pub(crate) chrome: ChromeGeometry,
    pub(crate) ui_theme: UiTheme,
    pub(crate) render_theme: corvnox_render::Theme,
    pub(crate) glyphs: Option<WindowGlyphs>,
    pub(crate) scrollback_lines: usize,
    pub(crate) clipboard: Clipboard,
    pub(crate) cursor: PhysicalPosition<f64>,
    pub(crate) config: WindowConfig,
    pub(crate) config_path: Option<PathBuf>,
    pub(crate) skins: SkinRegistry,
    pub(crate) overlays: OverlayState,
    pub(crate) history_search: Option<crate::ui::search::SearchState>,
    pub(crate) titlebar_hover: Option<TitlebarButton>,
    pub(crate) context_menu: Option<ContextMenuState>,
    pub(crate) scrollbar_drag: Option<ScrollbarDrag>,
    pub(crate) last_titlebar_click: Option<(Instant, PhysicalPosition<f64>)>,
    pub(crate) ui_font: UiFont,
    pub(crate) ui_small: UiFont,
    pub(crate) ui_tabs: UiFont,
    pub(crate) chrome_canvas: Option<Canvas>,
    pub(crate) chrome_canvas_signature: u64,
    pub(crate) menu_open: Option<usize>,
    pub(crate) effect_epoch: Instant,
    pub(crate) cursor_trail: CursorTrailTracker,
    /// Whether a new frame should be rendered.
    pub dirty: bool,
    /// Number of frames presented.
    pub frames: u64,
    /// Exit once the shell/child exits.
    pub should_exit: bool,
    pub(crate) last_activity: Option<Instant>,
    pub(crate) fullscreen: bool,
    pub(crate) smoke: bool,
    pub(crate) smoke_started: Instant,
    pub(crate) smoke_seen: bool,
    pub(crate) workspace: WorkspaceState,
}
