// SPDX-License-Identifier: GPL-3.0-or-later

//! Cell metrics derivation from config, DPI scale and zoom level.

use corvnox_render::CellMetrics;

use crate::config::WindowConfig;
use crate::fonts_bridge::WindowGlyphs;

use super::font::load_glyphs;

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
