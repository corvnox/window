// SPDX-License-Identifier: GPL-3.0-or-later

//! Active-tab indicator metrics and painting shared by the chrome renderer.
//!
//! Skin data decides the indicator kind ([`AccentPosition`]); this module owns
//! the compact geometry and drawing so the host painter stays declarative.

use corvnox_skins::AccentPosition;

use super::{Canvas, Color};

/// Scaled horizontal metrics reserved for a tab indicator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct IndicatorMetrics {
    /// Left padding inside a tab before title or dot.
    pub(crate) base_pad: u32,
    /// Radius of the active dot indicator.
    pub(crate) dot_radius: f32,
    /// Extra space reserved for the dot before the title.
    pub(crate) dot_space: u32,
}

/// Computes indicator metrics for `indicator` at DPI/style `scale`.
#[must_use]
pub(crate) fn indicator_metrics(indicator: AccentPosition, scale: f32) -> IndicatorMetrics {
    let base_pad = (12.0 * scale).round().max(8.0) as u32;
    let dot_radius = (2.6 * scale).max(1.8);
    let dot_space = if indicator == AccentPosition::Dot {
        (dot_radius * 2.0 + 6.0 * scale).round() as u32
    } else {
        0
    };
    IndicatorMetrics {
        base_pad,
        dot_radius,
        dot_space,
    }
}

/// Vertical space (physical pixels) a top/bottom indicator reserves so tab
/// labels stay clear of the active underline.
#[must_use]
pub(crate) fn indicator_reserve(indicator: AccentPosition, scale: f32) -> u32 {
    if !matches!(indicator, AccentPosition::Top | AccentPosition::Bottom) {
        return 0;
    }
    let line_h = (2.0 * scale).max(1.5);
    (line_h + 4.0 * scale).ceil().max(0.0) as u32
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_bottom_line_is_centered_and_compact() {
        let mut canvas = Canvas::new(120, 32);
        canvas.fill_rect(0, 0, 120, 32, Color::BLACK);
        let metrics = indicator_metrics(AccentPosition::Bottom, 1.0);
        paint_active_indicator(
            &mut canvas,
            Color::WHITE,
            AccentPosition::Bottom,
            (10.0, 4.0, 90.0, 24.0),
            1.0,
            metrics,
        );
        let mut lit = Vec::new();
        for y in 0..32 {
            for x in 0..120 {
                if canvas.pixel(x, y) == Some(Color::WHITE) {
                    lit.push((x, y));
                }
            }
        }
        assert!(!lit.is_empty());
        assert!(lit.iter().any(|&(_, y)| y >= 24), "line must sit at bottom");
        assert!(
            lit.iter().all(|&(_, y)| y < 28),
            "line must stay inside tab"
        );
        let width =
            lit.iter().map(|&(x, _)| x).max().unwrap() - lit.iter().map(|&(x, _)| x).min().unwrap();
        assert!((20..=30).contains(&width), "compact line width {width}");
    }

    #[test]
    fn line_indicator_reserves_vertical_text_space() {
        assert_eq!(indicator_reserve(AccentPosition::None, 1.0), 0);
        assert_eq!(indicator_reserve(AccentPosition::Dot, 1.0), 0);
        assert_eq!(indicator_reserve(AccentPosition::Bottom, 1.0), 6);
        assert!(indicator_reserve(AccentPosition::Top, 2.0) >= 12);
    }

    #[test]
    fn dot_metric_reserves_title_space() {
        let line = indicator_metrics(AccentPosition::Bottom, 1.0);
        let dot = indicator_metrics(AccentPosition::Dot, 1.0);
        assert_eq!(line.dot_space, 0);
        assert!(dot.dot_space > 0);
        assert!(dot.base_pad + dot.dot_space > line.base_pad);
    }
}
