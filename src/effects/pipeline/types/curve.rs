// SPDX-License-Identifier: GPL-3.0-or-later

//! Timing curve variants.

use super::animation::StepPosition;

/// Timing curve applied to normalised animation progress.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Curve {
    /// Identity curve.
    #[default]
    Linear,
    /// CSS `ease` cubic-bezier(0.25, 0.1, 0.25, 1.0).
    Ease,
    /// CSS `ease-in` cubic-bezier(0.42, 0.0, 1.0, 1.0).
    EaseIn,
    /// CSS `ease-out` cubic-bezier(0.0, 0.0, 0.58, 1.0).
    EaseOut,
    /// CSS `ease-in-out` cubic-bezier(0.42, 0.0, 0.58, 1.0).
    EaseInOut,
    /// CSS `step-start` (one jump at the start).
    StepStart,
    /// CSS `step-end` (one jump at the end).
    StepEnd,
    /// Custom cubic Bezier with `x1`/`x2` in `0..=1`.
    CubicBezier {
        /// First control point x.
        x1: f32,
        /// First control point y.
        y1: f32,
        /// Second control point x.
        x2: f32,
        /// Second control point y.
        y2: f32,
    },
    /// Stepped easing with a finite step count.
    Steps {
        /// Number of steps (`1..=MAX_STEP_COUNT`).
        count: u32,
        /// Step jump position.
        position: StepPosition,
    },
}
