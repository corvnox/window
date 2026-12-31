// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::error::EffectError;
use crate::effects::pipeline::*;

#[test]
fn rejects_invalid_values_and_numeric_ranges() {
    let cases = [
        "var float X NaN",
        "var float X inf",
        "var int X 999999999999",
        "var uint X -1",
        "var bool X yes",
        "var float3 X float3(1.0, 2.0)",
        "var float2 X vec2(1.0, NaN)",
        "var int BOLT_SEGMENTS notanint",
        "var float X 1.0 extra",
    ];
    for line in cases {
        let text = format!("{line}\nstartgroup\nshaders a\nendgroup\n");
        assert!(
            matches!(parse_pipeline(&text), Err(EffectError::InvalidValue { .. })),
            "{line}"
        );
    }

    let group_cases = [
        ("animation_stop 86400001", "animation_stop"),
        ("animation_step 0", "animation_step"),
        ("animation_step 1001", "animation_step"),
        ("animation_duration 0", "animation_duration"),
        ("animation_duration 86400001", "animation_duration"),
        ("animation_loops 1001", "animation_loops"),
        ("animation_reverse maybe", "animation_reverse"),
        ("animation_reverse 86400001", "animation_reverse"),
    ];
    for (line, field) in group_cases {
        let text = format!("startgroup\nshaders a\n{line}\nendgroup\n");
        assert!(
            matches!(parse_pipeline(&text), Err(EffectError::InvalidValue { field: got, .. }) if got == field),
            "{line}"
        );
    }

    let curve_cases = [
        "cubic-bezier(1.1, 0, 0, 1)",
        "cubic-bezier(0, 0, 1)",
        "cubic-bezier(0, NaN, 1, 1)",
        "steps(0)",
        "steps(1001)",
        "steps(2, middle)",
        "steps()",
        "bogus",
    ];
    for curve in curve_cases {
        let text = format!("startgroup\nshaders a\nanimation_curve {curve}\nendgroup\n");
        assert!(
            matches!(parse_pipeline(&text), Err(EffectError::InvalidCurve { .. })),
            "{curve}"
        );
    }

    let event_cases = [
        "animation_start nope",
        "animation_start user:",
        "animation_start user:bad name",
        "animation_start bell||focus-in",
        "animation_start bell|bell|bell|bell|bell|bell|bell|bell|bell",
    ];
    for line in event_cases {
        let text = format!("startgroup\nshaders a\n{line}\nendgroup\n");
        assert!(
            matches!(
                parse_pipeline(&text),
                Err(EffectError::InvalidEvent { .. } | EffectError::Limit { .. })
            ),
            "{line}"
        );
    }
}
