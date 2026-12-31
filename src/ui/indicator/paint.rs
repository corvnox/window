// SPDX-License-Identifier: GPL-3.0-or-later

//! Canvas painting for the active-tab indicator.

use corvnox_skins::AccentPosition;

use super::super::{Canvas, Color};
use super::IndicatorMetrics;

/// Draws the active-tab indicator inside `rect` (`x`, `y`, `w`, `h`).
///
/// `LineBottom`/`Bottom` is a compact centered pill near the bottom edge;
/// `Top` keeps legacy top positioning; `Dot` sits before the tab title.
/// The caller only invokes this for the active tab.
pub(crate) fn paint_active_indicator(
    canvas: &mut Canvas,
    color: Color,
    indicator: AccentPosition,
    rect: (f32, f32, f32, f32),
    scale: f32,
    metrics: IndicatorMetrics,
) {
    let (x, y, w, h) = rect;
    if indicator == AccentPosition::Dot {
        let cx = x + metrics.base_pad as f32 + metrics.dot_radius;
        let cy = y + h / 2.0;
        canvas.circle(cx, cy, metrics.dot_radius, color);
        return;
    }
    if !matches!(indicator, AccentPosition::Top | AccentPosition::Bottom) {
        return;
    }
    let line_h = (2.0 * scale).max(1.5);
    let inset = (12.0 * scale).max(8.0);
    let max_w = (w - inset * 2.0).max(0.0);
    let line_w = (w * 0.28).clamp(16.0 * scale, 28.0 * scale).min(max_w);
    if line_w <= 0.0 {
        return;
    }
    let lx = x + (w - line_w) / 2.0;
    let ly = match indicator {
        AccentPosition::Top => y + 1.5 * scale,
        AccentPosition::Bottom => y + h - line_h - 1.5 * scale,
        _ => y,
    };
    canvas.rounded_rect(lx, ly, line_w, line_h, line_h / 2.0, color);
}
