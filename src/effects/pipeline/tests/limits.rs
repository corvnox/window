// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::error::EffectError;
use crate::effects::pipeline::*;

#[test]
fn enforces_group_and_shader_limits() {
    let mut many_groups = String::new();
    for _ in 0..=MAX_GROUPS {
        many_groups.push_str("startgroup\nshaders a\nendgroup\n");
    }
    assert!(matches!(
        parse_pipeline(&many_groups),
        Err(EffectError::Limit {
            what: "groups",
            max: MAX_GROUPS,
            ..
        })
    ));

    let shaders = (0..=MAX_SHADERS_PER_GROUP)
        .map(|index| format!("s{index}"))
        .collect::<Vec<_>>()
        .join(" ");
    let text = format!("startgroup\nshaders {shaders}\nendgroup\n");
    assert!(matches!(
        parse_pipeline(&text),
        Err(EffectError::Limit {
            what: "shaders per group",
            max: MAX_SHADERS_PER_GROUP,
            ..
        })
    ));

    let empty_shaders = "startgroup\nshaders\nendgroup\n";
    assert!(matches!(
        parse_pipeline(empty_shaders),
        Err(EffectError::Syntax { .. })
    ));
    let bad_name = "startgroup\nshaders ../bad\nendgroup\n";
    assert!(matches!(
        parse_pipeline(bad_name),
        Err(EffectError::InvalidName { .. })
    ));
}

#[test]
fn enforces_line_and_file_size_limits() {
    let long_line = format!(
        "var float X {}\nstartgroup\nshaders a\nendgroup\n",
        "1".repeat(MAX_LINE_BYTES)
    );
    assert!(matches!(
        parse_pipeline(&long_line),
        Err(EffectError::LineTooLong {
            line: 1,
            max: MAX_LINE_BYTES,
            ..
        })
    ));
    let huge = "#".repeat(MAX_PIPELINE_BYTES + 1);
    assert!(matches!(
        parse_pipeline(&huge),
        Err(EffectError::TooLarge {
            max: MAX_PIPELINE_BYTES,
            ..
        })
    ));
}
