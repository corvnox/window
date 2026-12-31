// SPDX-License-Identifier: GPL-3.0-or-later

//! Live config application to renderer, theme, chrome and window material.

use corvnox_render::SoftwareRenderer;

use crate::app::state::AppState;
use crate::config::{ModuleId, TitlebarMode, WindowConfig};
use crate::error::WindowError;
use crate::gpu::MaterialState;
use crate::ui::{UiFont, UiTheme};

use super::metrics::metrics_and_glyphs;
use super::options::render_options;

impl AppState {
    /// Rebuilds renderer metrics, sprite options and system glyphs from config.
    pub(crate) fn rebuild_fonts(&mut self) {
        let (metrics, glyphs) = metrics_and_glyphs(&self.config, self.scale, self.zoom);
        self.metrics = metrics;
        let mut renderer = SoftwareRenderer::new(metrics);
        renderer.set_options(render_options(&self.config));
        self.renderer = renderer;
        self.glyphs = glyphs;
    }

    /// Drops every cached pane surface so all panes re-render next frame.
    pub(crate) fn invalidate_all_panes(&mut self) {
        for tab in &mut self.tabs {
            tab.invalidate_surfaces();
        }
    }

    /// Applies a validated configuration to the running window.
    ///
    /// Live changes cover theme tokens, chrome geometry, font metrics/system
    /// glyphs, `[ui.rendering]` sprite toggles, scrollback for new panes, the
    /// window title, titlebar mode (best-effort `set_decorations`), background
    /// and global opacity, window material/glass/fallback and the window
    /// creation-time transparency hint (best-effort without restart). Lowering
    /// opacity on a window created opaque stays opaque until restart, while
    /// raising it to `1.0` is always immediate; material fallbacks never fail
    /// the reload. A settings modal open against the previous config is closed
    /// so its draft cannot overwrite the reloaded values.
    pub fn apply_config(&mut self, config: WindowConfig) -> Result<(), WindowError> {
        let effects_changed = config.effects != self.config.effects;
        let previous_mode = self.config.titlebar_mode;
        if config.titlebar_mode != previous_mode {
            self.window
                .set_decorations(config.titlebar_mode == TitlebarMode::Native);
        }
        self.config = config.clone();
        let size = self.window.inner_size();
        let skin_names: Vec<String> = self
            .skins
            .list()
            .iter()
            .map(|skin| skin.name.clone())
            .collect();
        self.workspace
            .apply_config(&config, size.width, size.height, &skin_names);
        self.tab_color_rules = crate::ui::TabColorRules::from_config(&config.ui.tabs);
        self.scrollback_lines = config.scrollback_lines;
        self.chrome = crate::app::state::skin::chrome_geometry(&config, self.scale, &self.skins);
        self.ui_theme = UiTheme::from_config(&config.theme);
        self.render_theme = self.ui_theme.render_theme();
        self.rebuild_fonts();
        self.ui_tabs = UiFont::system(f64::from(config.ui.tabs.font_size) as f32, self.scale);
        let request = crate::gpu::material_request(&config);
        let resolution = crate::hosts::apply_window_material(self.window.as_ref(), request);
        let glass = crate::gpu::glass_for_config(&config, resolution);
        self.gpu.set_background_opacity(config.ui.window.opacity);
        self.gpu.set_opacity(config.opacity);
        self.gpu
            .set_material_state(MaterialState::new(resolution, glass));
        if self.overlays.settings_open() {
            self.overlays.settings.close();
        }
        self.close_menu();
        self.cancel_context_menu();
        self.cancel_scrollbar_drag();
        self.refresh_title();
        self.invalidate_all_panes();
        let size = self.window.inner_size();
        self.resize_all(size.width, size.height)?;
        self.gpu.apply_effects_config(&config.effects);
        if effects_changed || !config.effects.enabled || config.effects.shaders.is_empty() {
            self.cursor_trail.clear();
        }
        self.dirty = true;
        Ok(())
    }

    pub(crate) fn toggle_module(&mut self, module: ModuleId) -> Result<(), WindowError> {
        let mut config = self.config.clone();
        config.ui.toggle_module(module);
        self.apply_config(config)
    }
}
