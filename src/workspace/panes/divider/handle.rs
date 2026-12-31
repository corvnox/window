// SPDX-License-Identifier: GPL-3.0-or-later

//! Split divider handle and drag state.

use crate::panes::{Axis, Rect};

/// One draggable split divider.
#[derive(Clone, Debug, PartialEq)]
pub struct DividerHandle {
    /// Path from root (`false` first, `true` second).
    pub path: Vec<bool>,
    /// Split axis.
    pub axis: Axis,
    /// Container rectangle in content coordinates.
    pub container: Rect,
    /// Divider hit rectangle in content coordinates.
    pub rect: Rect,
    /// Current first-child ratio.
    pub ratio: f32,
}

/// Active mouse drag on a divider.
#[derive(Clone, Debug, PartialEq)]
pub struct DividerDrag {
    /// Dragged divider path.
    pub path: Vec<bool>,
    /// Dragged split axis.
    pub axis: Axis,
    /// Container rectangle in content coordinates.
    pub container: Rect,
}

impl DividerDrag {
    /// Creates a drag from a handle.
    #[must_use]
    pub fn from_handle(handle: &DividerHandle) -> Self {
        Self {
            path: handle.path.clone(),
            axis: handle.axis,
            container: handle.container,
        }
    }

    /// Computes clamped ratio `0.1..=0.9` for cursor position (content-local).
    #[must_use]
    pub fn ratio_at(&self, x: f64, y: f64) -> f32 {
        drag_ratio(&self.container, self.axis, x, y)
    }
}

/// Computes a clamped ratio for a pointer position inside a split container.
#[must_use]
pub fn drag_ratio(container: &Rect, axis: Axis, x: f64, y: f64) -> f32 {
    let (origin, extent, position) = match axis {
        Axis::Horizontal => (f64::from(container.x), f64::from(container.width), x),
        Axis::Vertical => (f64::from(container.y), f64::from(container.height), y),
    };
    if extent <= 0.0 || !position.is_finite() {
        return 0.5;
    }
    let ratio = ((position - origin) / extent) as f32;
    if ratio.is_finite() {
        ratio.clamp(0.1, 0.9)
    } else {
        0.5
    }
}
