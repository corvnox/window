// SPDX-License-Identifier: GPL-3.0-or-later

//! Live config application: metrics, fonts, theme, chrome, titlebar, opacity.

use std::path::Path;

use corvnox_render::{CellMetrics, RenderOptions, SoftwareRenderer};

use crate::config::{TitlebarMode, WindowConfig};
use crate::error::WindowError;
use crate::fonts_bridge::WindowGlyphs;
use crate::gpu::MaterialState;
use crate::ui::{UiFont, UiTheme};

use super::AppState;

/// Logical size multiplier for zoom levels 1x, 1.5x and 2x.
const ZOOM_FACTORS: [f64; 3] = [1.0, 1.5, 2.0];

/// Computes cell metrics and optional system glyphs for a config/scale/zoom.
///
/// With the system font enabled and loadable, `[font].size` scaled by DPI and
/// zoom drives rasterization and the engine's own integer cell metrics. Font
/// selection prefers an explicit `[font].path`, then a `[font].family` match,
/// then system discovery; any invalid/unmatched selection falls back to system
/// discovery at runtime. When the engine is unavailable or disabled, the
/// fallback `cell_width` / `cell_height` values scaled by DPI are used with the
/// built-in bitmap font.
#[must_use]
pub(crate) fn metrics_and_glyphs(
    config: &WindowConfig,
    scale: f64,
    zoom: u8,
) -> (CellMetrics, Option<WindowGlyphs>) {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let factor = ZOOM_FACTORS[usize::from(zoom.min(2))];
    let px = |logical: f64| -> u32 {
        let value = (logical * factor * scale).round();
        if value.is_finite() && value >= 1.0 {
            value.min(f64::from(u32::MAX)) as u32
        } else {
            1
        }
    };
    let padding = {
        let value = (f64::from(config.padding) * scale).round();
        if value.is_finite() && value > 0.0 {
            value.min(f64::from(u32::MAX)) as u32
        } else {
            0
        }
    };
    if config.system_font_enabled() {
        let font_px = (f64::from(config.font.size) * factor * scale)
            .round()
            .clamp(1.0, f64::from(fonts::MAX_PX_SIZE)) as f32;
        if let Some(glyphs) = load_glyphs(&config.font, font_px) {
            let (cell_width, cell_height) = glyphs.cell_metrics();
            if let Ok(metrics) = CellMetrics::new(cell_width, cell_height, padding) {
                return (metrics, Some(glyphs));
            }
        }
    }
    let metrics = CellMetrics::new(
        px(f64::from(config.cell_width)),
        px(f64::from(config.cell_height)),
        padding,
    )
    .unwrap_or(CellMetrics::DEFAULT);
    (metrics, None)
}

/// Maps `[ui.rendering]` glyph toggles to software renderer sprite options.
pub(super) fn render_options(config: &WindowConfig) -> RenderOptions {
    let rendering = config.ui.rendering;
    RenderOptions {
        prefer_font: rendering.prefer_font,
        box_drawing: rendering.box_drawing,
        block_elements: rendering.block_elements,
        braille: rendering.braille,
    }
}

/// Resolves explicit path, then family preference, then system discovery.
fn load_glyphs(font: &crate::config::FontConfig, px_size: f32) -> Option<WindowGlyphs> {
    let from_path = font
        .path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .and_then(|path| WindowGlyphs::from_path(Path::new(path), px_size));
    if from_path.is_some() {
        return from_path;
    }
    let from_family = font
        .family
        .as_deref()
        .map(str::trim)
        .filter(|family| !family.is_empty())
        .and_then(|family| WindowGlyphs::from_family(family, px_size));
    from_family.or_else(|| WindowGlyphs::system(px_size))
}

impl AppState {
    /// Rebuilds renderer metrics, sprite options and system glyphs from config.
    pub(super) fn rebuild_fonts(&mut self) {
        let (metrics, glyphs) = metrics_and_glyphs(&self.config, self.scale, self.zoom);
        self.metrics = metrics;
        let mut renderer = SoftwareRenderer::new(metrics);
        renderer.set_options(render_options(&self.config));
        self.renderer = renderer;
        self.glyphs = glyphs;
    }

    /// Drops every cached pane surface so all panes re-render next frame.
    pub(super) fn invalidate_all_panes(&mut self) {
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
        self.tab_color_rules = crate::ui::TabColorRules::from_config(&config.ui.tabs);
        self.scrollback_lines = config.scrollback_lines;
        self.chrome = super::skin::chrome_geometry(&config, self.scale, &self.skins);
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

    /// Current applied config.
    #[must_use]
    pub fn config(&self) -> &WindowConfig {
        &self.config
    }

    /// Effective opacity the presenter is applying (1.0 when opaque fallback).
    #[must_use]
    pub fn effective_opacity(&self) -> f32 {
        self.gpu.effective_opacity()
    }

    /// Whether the presenter surface supports non-opaque compositing.
    #[must_use]
    pub fn supports_transparency(&self) -> bool {
        self.gpu.supports_transparency()
    }

    /// Whether internal glass blur is active for the applied material.
    #[must_use]
    pub fn glass_enabled(&self) -> bool {
        self.gpu.glass_enabled()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{FontConfig, UiConfig};
    use crate::ui::ChromeGeometry;

    fn fallback_config() -> WindowConfig {
        WindowConfig {
            cell_width: 8,
            cell_height: 16,
            padding: 2,
            font: FontConfig {
                size: 15,
                use_system: false,
                ..FontConfig::default()
            },
            use_system_font: None,
            ..WindowConfig::default()
        }
    }

    #[test]
    fn fallback_metrics_scale_with_dpi_and_zoom() {
        let config = fallback_config();
        let (metrics, glyphs) = metrics_and_glyphs(&config, 2.0, 0);
        assert!(glyphs.is_none());
        assert_eq!(metrics.cell_width(), 16);
        assert_eq!(metrics.cell_height(), 32);
        assert_eq!(metrics.padding(), 4);

        let (zoomed, glyphs) = metrics_and_glyphs(&config, 1.0, 1);
        assert!(glyphs.is_none());
        assert_eq!(zoomed.cell_width(), 12);
        assert_eq!(zoomed.cell_height(), 24);
        assert_eq!(zoomed.padding(), 2);

        let (double, _) = metrics_and_glyphs(&config, 1.0, 2);
        assert_eq!(double.cell_width(), 16);
        assert_eq!(double.cell_height(), 32);

        for bad_scale in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let (safe, _) = metrics_and_glyphs(&config, bad_scale, 0);
            assert_eq!(safe.cell_width(), 8);
            assert_eq!(safe.cell_height(), 16);
        }
        let (clamped, _) = metrics_and_glyphs(&config, 1.0, 99);
        assert_eq!(clamped.cell_width(), 16);
    }

    #[test]
    fn system_font_path_is_used_when_enabled_without_regressing_metrics() {
        let config = WindowConfig {
            cell_width: 8,
            cell_height: 16,
            padding: 1,
            font: FontConfig {
                size: 16,
                use_system: true,
                ..FontConfig::default()
            },
            use_system_font: None,
            ..WindowConfig::default()
        };
        let (metrics, glyphs) = metrics_and_glyphs(&config, 1.0, 0);
        assert!(metrics.cell_width() >= 1);
        assert!(metrics.cell_height() >= 1);
        assert_eq!(metrics.padding(), 1);
        if let Some(glyphs) = glyphs {
            assert_eq!(
                glyphs.cell_metrics(),
                (metrics.cell_width(), metrics.cell_height())
            );
            assert_eq!(glyphs.glyph_metrics().cell_width, metrics.cell_width());
        }
    }

    #[test]
    fn explicit_path_and_family_select_fonts_and_invalid_path_falls_back() {
        let Some(system) = WindowGlyphs::system(16.0) else {
            return;
        };
        let system_path = system.primary_path().to_path_buf();
        let mut config = WindowConfig {
            cell_width: 8,
            cell_height: 16,
            padding: 1,
            font: FontConfig {
                size: 16,
                use_system: true,
                path: Some(system_path.to_string_lossy().into_owned()),
                family: Some("definitely-no-such-family".to_owned()),
            },
            use_system_font: None,
            ..WindowConfig::default()
        };
        let (metrics, glyphs) = metrics_and_glyphs(&config, 1.0, 0);
        let glyphs = glyphs.expect("explicit path should load");
        assert_eq!(glyphs.primary_path(), system_path.as_path());
        assert_eq!(
            (metrics.cell_width(), metrics.cell_height()),
            glyphs.cell_metrics()
        );
        assert_eq!(metrics.padding(), 1);

        let stem = system_path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_owned();
        config.font.path = None;
        config.font.family = Some(stem);
        let (metrics, glyphs) = metrics_and_glyphs(&config, 1.0, 0);
        let glyphs = glyphs.expect("family should match the discovered font");
        assert!(glyphs.primary_path().is_file());
        assert_eq!(
            (metrics.cell_width(), metrics.cell_height()),
            glyphs.cell_metrics()
        );

        config.font.path = Some("/definitely/not/a/real/font.ttf".to_owned());
        config.font.family = Some("definitely-no-such-family".to_owned());
        let (metrics, glyphs) = metrics_and_glyphs(&config, 1.0, 0);
        if let Some(glyphs) = glyphs {
            assert_eq!(
                (metrics.cell_width(), metrics.cell_height()),
                glyphs.cell_metrics()
            );
        } else {
            assert_eq!((metrics.cell_width(), metrics.cell_height()), (8, 16));
        }
    }

    #[test]
    fn chrome_geometry_tracks_titlebar_mode() {
        let config = WindowConfig {
            ui: UiConfig::default(),
            titlebar_mode: TitlebarMode::Custom,
            ..WindowConfig::default()
        };
        let chrome = ChromeGeometry::from_config(&config.ui, config.titlebar_mode, 1.0);
        assert!(chrome.titlebar_height > 0);
        let native = ChromeGeometry::from_config(&config.ui, TitlebarMode::Native, 1.0);
        assert_eq!(native.titlebar_height, 0);
    }

    #[test]
    fn render_options_track_ui_rendering_toggles() {
        let mut config = fallback_config();
        assert_eq!(
            render_options(&config),
            RenderOptions {
                prefer_font: false,
                box_drawing: true,
                block_elements: true,
                braille: true,
            }
        );
        config.ui.rendering.prefer_font = true;
        config.ui.rendering.box_drawing = false;
        config.ui.rendering.block_elements = false;
        config.ui.rendering.braille = false;
        assert_eq!(
            render_options(&config),
            RenderOptions {
                prefer_font: true,
                box_drawing: false,
                block_elements: false,
                braille: false,
            }
        );
        let renderer =
            SoftwareRenderer::with_options(CellMetrics::DEFAULT, render_options(&config));
        assert_eq!(renderer.options(), render_options(&config));
    }
}
