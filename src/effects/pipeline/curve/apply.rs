// SPDX-License-Identifier: GPL-3.0-or-later

//! Curve evaluation at normalised progress.

use crate::effects::pipeline::types::{Curve, StepPosition};

use super::bezier::cubic_bezier;
use super::steps::steps_eval;

impl Curve {
    /// Evaluates the curve at `progress`, clamping input and output to `0..=1`.
    #[must_use]
    pub fn apply(self, progress: f32) -> f32 {
        let t = if progress.is_finite() {
            progress.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let value = match self {
            Self::Linear => t,
            Self::Ease => cubic_bezier(t, 0.25, 0.1, 0.25, 1.0),
            Self::EaseIn => cubic_bezier(t, 0.42, 0.0, 1.0, 1.0),
            Self::EaseOut => cubic_bezier(t, 0.0, 0.0, 0.58, 1.0),
            Self::EaseInOut => cubic_bezier(t, 0.42, 0.0, 0.58, 1.0),
            Self::StepStart => steps_eval(t, 1, StepPosition::JumpStart),
            Self::StepEnd => steps_eval(t, 1, StepPosition::JumpEnd),
            Self::CubicBezier { x1, y1, x2, y2 } => cubic_bezier(t, x1, y1, x2, y2),
            Self::Steps { count, position } => steps_eval(t, count, position),
        };
        if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}
