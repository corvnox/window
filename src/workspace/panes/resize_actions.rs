// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard resize direction mapping and step clamping.

use crate::panes::Axis;

/// Directional divider resize request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Move divider left.
    Left,
    /// Move divider right.
    Right,
    /// Move divider up.
    Up,
    /// Move divider down.
    Down,
}

impl Direction {
    /// Returns `(axis, delta_sign)` for this direction.
    #[must_use]
    pub const fn target(self) -> (Axis, f32) {
        match self {
            Self::Left => (Axis::Horizontal, -1.0),
            Self::Right => (Axis::Horizontal, 1.0),
            Self::Up => (Axis::Vertical, -1.0),
            Self::Down => (Axis::Vertical, 1.0),
        }
    }
}

/// Computes the clamped next ratio for a directional keyboard resize.
#[must_use]
pub fn resize_target(direction: Direction, ratio: f32, step: f32) -> f32 {
    let (_, sign) = direction.target();
    let step = if step.is_finite() {
        step.clamp(0.01, 0.5)
    } else {
        0.05
    };
    (ratio + sign * step).clamp(0.1, 0.9)
}
