// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::pipeline::*;

#[test]
fn curve_evaluation_matches_css_basics() {
    assert!((Curve::Linear.apply(0.25) - 0.25).abs() < 1.0e-6);
    assert_eq!(Curve::Linear.apply(-1.0), 0.0);
    assert_eq!(Curve::Linear.apply(2.0), 1.0);
    assert!((Curve::EaseIn.apply(0.5) - 0.315).abs() < 0.05);
    assert!((Curve::EaseOut.apply(0.5) - 0.685).abs() < 0.05);
    assert!((Curve::EaseInOut.apply(0.5) - 0.5).abs() < 0.02);
    assert!((Curve::Ease.apply(0.5) - 0.8).abs() < 0.05);
    let identity = Curve::CubicBezier {
        x1: 0.0,
        y1: 0.0,
        x2: 1.0,
        y2: 1.0,
    };
    assert!((identity.apply(0.3) - 0.3).abs() < 1.0e-4);
    assert_eq!(Curve::StepStart.apply(0.0), 0.0);
    assert_eq!(Curve::StepStart.apply(0.1), 1.0);
    assert_eq!(Curve::StepEnd.apply(0.9), 0.0);
    assert_eq!(Curve::StepEnd.apply(1.0), 1.0);
    let steps_end = Curve::Steps {
        count: 4,
        position: StepPosition::JumpEnd,
    };
    assert_eq!(steps_end.apply(0.1), 0.0);
    assert_eq!(steps_end.apply(0.25), 0.25);
    assert_eq!(steps_end.apply(0.99), 0.75);
    assert_eq!(steps_end.apply(1.0), 1.0);
    let steps_start = Curve::Steps {
        count: 4,
        position: StepPosition::JumpStart,
    };
    assert_eq!(steps_start.apply(0.0), 0.0);
    assert_eq!(steps_start.apply(0.1), 0.25);
    assert_eq!(steps_start.apply(1.0), 1.0);
}
