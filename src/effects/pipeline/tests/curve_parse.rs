// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::pipeline::*;

#[test]
fn parses_all_curve_forms() {
    for (text, expected) in [
        ("linear", Curve::Linear),
        ("ease", Curve::Ease),
        ("ease-in", Curve::EaseIn),
        ("ease-out", Curve::EaseOut),
        ("ease-in-out", Curve::EaseInOut),
        ("step-start", Curve::StepStart),
        ("step-end", Curve::StepEnd),
        (
            "cubic-bezier(0, 0, 1, 1)",
            Curve::CubicBezier {
                x1: 0.0,
                y1: 0.0,
                x2: 1.0,
                y2: 1.0,
            },
        ),
        (
            "steps(4)",
            Curve::Steps {
                count: 4,
                position: StepPosition::JumpEnd,
            },
        ),
        (
            "steps(4, start)",
            Curve::Steps {
                count: 4,
                position: StepPosition::JumpStart,
            },
        ),
        (
            "steps(2, jump-end)",
            Curve::Steps {
                count: 2,
                position: StepPosition::JumpEnd,
            },
        ),
    ] {
        let text = format!("startgroup\nshaders a\nanimation_curve {text}\nendgroup\n");
        let pipeline = parse_pipeline(&text).expect("curve");
        assert_eq!(pipeline.groups[0].animation.curve, expected, "{text}");
    }
}
