// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::error::EffectError;
use crate::effects::pipeline::*;

#[test]
fn rejects_duplicate_and_invalid_group_directives() {
    let duplicated = [
        "shaders a\nshaders b",
        "animation_start bell\nanimation_start bell",
        "animation_toggle bell\nanimation_toggle bell",
        "animation_stop 10\nanimation_stop 20",
        "animation_step 8\nanimation_step 16",
        "animation_curve linear\nanimation_curve ease",
        "animation_duration 10\nanimation_duration 20",
        "animation_reverse yes\nanimation_reverse no",
        "animation_loops 1\nanimation_loops 2",
        "output_texture a\noutput_texture b",
        "attach\nattach",
    ];
    for body in duplicated {
        let text = format!("startgroup\nshaders a\n{body}\nendgroup\n");
        if body.starts_with("shaders") {
            assert!(matches!(
                parse_pipeline(&text),
                Err(EffectError::Duplicate { .. })
            ));
        } else {
            let wrapped = if body.starts_with("shaders") {
                format!("startgroup\n{body}\nendgroup\n")
            } else {
                text
            };
            assert!(
                matches!(parse_pipeline(&wrapped), Err(EffectError::Duplicate { .. })),
                "{body}"
            );
        }
    }
    assert!(matches!(
        parse_pipeline("startgroup\nshaders a\nduplicate\nendgroup\n"),
        Err(EffectError::UnknownDirective { .. })
    ));
    assert!(matches!(
        parse_pipeline("textures a\ntextures b\nstartgroup\nshaders a\nendgroup\n"),
        Err(EffectError::Duplicate { .. })
    ));
    assert!(matches!(
        parse_pipeline("startgroup\nshaders a\nvar float X 1.0\nvar float X 2.0\nendgroup\n"),
        Err(EffectError::Duplicate { .. })
    ));
}
