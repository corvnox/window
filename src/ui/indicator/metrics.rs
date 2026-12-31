// SPDX-License-Identifier: GPL-3.0-or-later

//! Scaled active-tab indicator metrics.

use corvnox_skins::AccentPosition;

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
