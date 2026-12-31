// SPDX-License-Identifier: GPL-3.0-or-later

//! AppState construction with an explicit skin registry.

use std::sync::Arc;
use std::time::Instant;

use corvnox_render::SoftwareRenderer;
use winit::dpi::PhysicalPosition;
use winit::window::Window;

use crate::app::state::Tab;
use crate::app::state::config::metrics_and_glyphs;
use crate::app::state::effects::CursorTrailTracker;
use crate::app::state::workspace::WorkspaceState;
use crate::clipboard::Clipboard;
use crate::config::{SkinRegistry, WindowConfig};
use crate::error::WindowError;
use crate::gpu::GpuPresenter;
use crate::session_bridge::SessionBridge;
use crate::ui::{OverlayState, TabColorRules, UiFont, UiTheme};

use super::model::AppState;

impl AppState {
    /// Creates state with a preloaded skin registry (built-ins plus customs).
    pub fn new_with_registry(
        window: Arc<Window>,
        session: SessionBridge,
        mut gpu: GpuPresenter,
        config: WindowConfig,
        scale: f64,
        smoke: bool,
        skins: SkinRegistry,
    ) -> Result<Self, WindowError> {
        gpu.apply_effects_config(&config.effects);
        let effect_epoch = Instant::now();
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let (metrics, glyphs) = metrics_and_glyphs(&config, scale, 0);
        let chrome = crate::app::state::skin::chrome_geometry(&config, scale, &skins);
        let ui_theme = UiTheme::from_config(&config.theme);
        let scrollback_lines = config.scrollback_lines;
        let tab_font_size = f64::from(config.ui.tabs.font_size) as f32;
        let size = window.inner_size();
        let skin_names: Vec<String> = skins.list().iter().map(|skin| skin.name.clone()).collect();
        let workspace = WorkspaceState::new(&config, size.width, size.height, &skin_names);
        let state = Self {
            window,
            tabs: vec![Tab::new(1, session, "Tab 1".to_owned())],
            next_tab_id: 2,
            tab_color_rules: TabColorRules::from_config(&config.ui.tabs),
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
            config_path: None,
            skins,
            overlays: OverlayState::new(),
            history_search: None,
            titlebar_hover: None,
            context_menu: None,
            scrollbar_drag: None,
            last_titlebar_click: None,
            ui_font: UiFont::system(13.0, scale),
            ui_small: UiFont::system(11.0, scale),
            ui_tabs: UiFont::system(tab_font_size, scale),
            chrome_canvas: None,
            chrome_canvas_signature: 0,
            menu_open: None,
            effect_epoch,
            cursor_trail: CursorTrailTracker::default(),
            dirty: true,
            frames: 0,
            should_exit: false,
            last_activity: Some(Instant::now()),
            fullscreen: false,
            smoke,
            smoke_started: Instant::now(),
            smoke_seen: false,
            workspace,
        };
        state.refresh_title();
        Ok(state)
    }
}
