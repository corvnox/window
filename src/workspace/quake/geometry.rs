// SPDX-License-Identifier: GPL-3.0-or-later

//! Quick terminal dropdown geometry and hit testing.

use crate::config::QuakeConfig;
use crate::panes::Rect;

/// Computed quick-terminal rectangle and hit-test model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuakeGeometry {
    /// Visible panel rectangle.
    pub rect: Rect,
    /// Whether anchored to the top edge.
    pub top: bool,
}

impl QuakeGeometry {
    /// Computes geometry from window dimensions and configuration.
    #[must_use]
    pub fn compute(width: u32, height: u32, config: &QuakeConfig) -> Option<Self> {
        if width == 0 || height == 0 {
            return None;
        }
        let panel_w = (u64::from(width) * u64::from(config.width_percent) / 100) as u32;
        let panel_h = (u64::from(height) * u64::from(config.height_percent) / 100) as u32;
        let panel_w = panel_w.max(1).min(width);
        let panel_h = panel_h.max(1).min(height);
        let x = width.saturating_sub(panel_w) / 2;
        let y = if config.top {
            0
        } else {
            height.saturating_sub(panel_h)
        };
        Some(Self {
            rect: Rect::new(x, y, panel_w, panel_h),
            top: config.top,
        })
    }

    /// Whether a window point is inside the visible quick terminal.
    #[must_use]
    pub fn hit(&self, x: f64, y: f64) -> bool {
        self.rect.contains_point(x, y)
    }
}
