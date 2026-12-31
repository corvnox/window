// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::pipeline::*;
use crate::effects::vars::VarValue;

#[test]
fn parses_full_group_and_comments() {
    let text = r#"
        # top comment
        textures a persist
        var float TOP 1.5
        var bool FLAG true

        startgroup
            shaders previous
        endgroup

        startgroup # inline comment
            shaders first second
            var float TOP 2.5
            var float3 COLOR float3(0.1, 0.2, 0.3)
            animation_start cursor-trail-move|bell|user:demo.event
            animation_stop 720
            animation_step 16
            animation_curve cubic-bezier(0.25, 0.1, 0.25, 1.0)
            animation_toggle focus-in|focus-out
            animation_duration 900
            animation_reverse yes
            animation_loops 3
            attach
            output_texture persist
        endgroup
    "#;
    let pipeline = parse_pipeline(text).expect("full pipeline");
    assert_eq!(
        pipeline.textures,
        vec![TextureName::A, TextureName::Persist]
    );
    assert_eq!(pipeline.vars.get("TOP"), Some(&VarValue::Float(1.5)));
    assert_eq!(pipeline.vars.get("FLAG"), Some(&VarValue::Bool(true)));
    assert_eq!(pipeline.groups.len(), 2);
    assert_eq!(pipeline.groups[0].shaders, vec!["previous"]);
    let group = &pipeline.groups[1];
    assert_eq!(group.shaders, vec!["first", "second"]);
    assert_eq!(group.vars.get("TOP"), Some(&VarValue::Float(2.5)));
    assert_eq!(
        group.vars.get("COLOR"),
        Some(&VarValue::Vec3([0.1, 0.2, 0.3]))
    );
    assert_eq!(
        group.animation.start_events,
        vec![
            Event::CursorTrailMove,
            Event::Bell,
            Event::User("demo.event".to_owned()),
        ]
    );
    assert_eq!(group.animation.stop, StopCondition::AfterMs(720));
    assert_eq!(group.animation.step_ms, Some(16));
    assert_eq!(
        group.animation.curve,
        Curve::CubicBezier {
            x1: 0.25,
            y1: 0.1,
            x2: 0.25,
            y2: 1.0
        }
    );
    assert_eq!(
        group.animation.toggle_events,
        vec![Event::FocusIn, Event::FocusOut]
    );
    assert_eq!(group.animation.duration_ms, Some(900));
    assert_eq!(group.animation.reverse, ReverseMode::Yes);
    assert_eq!(group.animation.loops, 3);
    assert!(group.attach);
    assert_eq!(group.output_texture, OutputTexture::Persist);
}
