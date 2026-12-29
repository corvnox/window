// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::effects::error::EffectError;
use crate::effects::vars::VarValue;

const MINIMAL: &str = "startgroup\n shaders demo\nendgroup\n";

#[test]
fn parses_minimal_pipeline_with_defaults() {
    let pipeline = parse_pipeline(MINIMAL).expect("minimal pipeline");
    assert_eq!(pipeline.textures, Pipeline::default_textures());
    assert!(pipeline.vars.is_empty());
    assert_eq!(pipeline.groups.len(), 1);
    let group = &pipeline.groups[0];
    assert_eq!(group.shaders, vec!["demo"]);
    assert_eq!(group.output_texture, OutputTexture::Default);
    assert!(!group.attach);
    assert_eq!(group.animation.loops, 1);
    assert_eq!(group.animation.curve, Curve::Linear);
    assert_eq!(group.animation.stop, StopCondition::Never);
    assert!(group.animation.start_events.is_empty());
}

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

#[test]
fn parses_animation_variants() {
    let text = r#"
        startgroup
            shaders a
            animation_start bell|focus-in|focus-out
            animation_stop focus-out
            animation_curve ease-in-out
            animation_reverse 250
            animation_loops 0
            output_texture b
        endgroup
    "#;
    let pipeline = parse_pipeline(text).expect("variants");
    let anim = &pipeline.groups[0].animation;
    assert_eq!(
        anim.start_events,
        vec![Event::Bell, Event::FocusIn, Event::FocusOut]
    );
    assert_eq!(anim.stop, StopCondition::OnEvent(Event::FocusOut));
    assert_eq!(anim.curve, Curve::EaseInOut);
    assert_eq!(anim.reverse, ReverseMode::AfterMs(250));
    assert_eq!(anim.loops, 0);
    assert_eq!(pipeline.groups[0].output_texture, OutputTexture::B);

    let never = "startgroup\nshaders a\nanimation_stop never\nanimation_reverse no\noutput_texture a\nendgroup\n";
    let pipeline = parse_pipeline(never).expect("never");
    assert_eq!(pipeline.groups[0].animation.stop, StopCondition::Never);
    assert_eq!(pipeline.groups[0].animation.reverse, ReverseMode::No);
    assert_eq!(pipeline.groups[0].output_texture, OutputTexture::A);
}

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

#[test]
fn effective_vars_override_top_level() {
    let text = r#"
        var float X 1.0
        var int N 2
        startgroup
            shaders a
            var float X 3.0
        endgroup
        startgroup
            shaders b
        endgroup
    "#;
    let pipeline = parse_pipeline(text).expect("vars");
    let first = pipeline.effective_vars(0);
    assert_eq!(first.get("X"), Some(&VarValue::Float(3.0)));
    assert_eq!(first.get("N"), Some(&VarValue::Int(2)));
    let second = pipeline.effective_vars(1);
    assert_eq!(second.get("X"), Some(&VarValue::Float(1.0)));
    assert_eq!(pipeline.shader_names(), vec!["a", "b"]);
}

#[test]
fn rejects_unknown_and_misplaced_directives() {
    assert!(matches!(
        parse_pipeline("bogus\n"),
        Err(EffectError::UnknownDirective { line: 1, .. })
    ));
    assert!(matches!(
        parse_pipeline("animation_stop 10\n"),
        Err(EffectError::UnexpectedDirective { line: 1, .. })
    ));
    assert!(matches!(
        parse_pipeline("startgroup\ntextures a\nendgroup\n"),
        Err(EffectError::UnexpectedDirective { line: 2, .. })
    ));
    assert!(matches!(
        parse_pipeline("startgroup\nendgroup\n"),
        Err(EffectError::Syntax { .. })
    ));
    assert!(matches!(
        parse_pipeline("shaders a\n"),
        Err(EffectError::UnexpectedDirective { line: 1, .. })
    ));
    assert!(matches!(
        parse_pipeline("startgroup\nshaders a\nstartgroup\nendgroup\n"),
        Err(EffectError::UnexpectedDirective { line: 3, .. })
    ));
    assert!(matches!(
        parse_pipeline("endgroup\n"),
        Err(EffectError::UnexpectedEndgroup { line: 1 })
    ));
    assert!(matches!(
        parse_pipeline("startgroup\nshaders a\n"),
        Err(EffectError::UnterminatedGroup { line: 1 })
    ));
    assert!(matches!(
        parse_pipeline("# only comments\n\n"),
        Err(EffectError::EmptyPipeline)
    ));
}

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

#[test]
fn rejects_attach_on_first_group() {
    let text = "startgroup\nshaders a\nattach\nendgroup\n";
    assert!(matches!(
        parse_pipeline(text),
        Err(EffectError::InvalidValue {
            field: "attach",
            ..
        })
    ));
    let ok = "startgroup\nshaders a\nendgroup\nstartgroup\nshaders b\nattach\nendgroup\n";
    let pipeline = parse_pipeline(ok).expect("second group can attach");
    assert!(pipeline.groups[1].attach);
}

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
fn enforces_var_limits() {
    let mut scope = String::new();
    for index in 0..=MAX_VARS_PER_SCOPE {
        scope.push_str(&format!("var float V{index} 1.0\n"));
    }
    scope.push_str("startgroup\nshaders a\nendgroup\n");
    assert!(matches!(
        parse_pipeline(&scope),
        Err(EffectError::Limit {
            what: "vars in scope",
            max: MAX_VARS_PER_SCOPE,
            ..
        })
    ));

    let mut total = String::new();
    for index in 0..MAX_VARS_PER_SCOPE {
        total.push_str(&format!("var float V{index} 1.0\n"));
    }
    for group in 0..4 {
        total.push_str("startgroup\nshaders a\n");
        for index in 0..MAX_VARS_PER_SCOPE {
            total.push_str(&format!("var float G{group}_{index} 1.0\n"));
        }
        total.push_str("endgroup\n");
    }
    assert!(matches!(
        parse_pipeline(&total),
        Err(EffectError::Limit {
            what: "vars in pipeline",
            max: MAX_VARS_TOTAL,
            ..
        })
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

#[test]
fn rejects_invalid_names_and_textures() {
    let bad_var = "var float 1name 1.0\nstartgroup\nshaders a\nendgroup\n";
    assert!(matches!(
        parse_pipeline(bad_var),
        Err(EffectError::InvalidName { .. })
    ));
    let bad_type = "var matrix X 1.0\nstartgroup\nshaders a\nendgroup\n";
    assert!(matches!(
        parse_pipeline(bad_type),
        Err(EffectError::InvalidValue {
            field: "var type",
            ..
        })
    ));
    let bad_textures = "textures a a\nstartgroup\nshaders a\nendgroup\n";
    assert!(matches!(
        parse_pipeline(bad_textures),
        Err(EffectError::InvalidValue {
            field: "textures",
            ..
        })
    ));
    let bad_texture = "textures x\nstartgroup\nshaders a\nendgroup\n";
    assert!(matches!(
        parse_pipeline(bad_texture),
        Err(EffectError::InvalidValue {
            field: "textures",
            ..
        })
    ));
    let too_many_textures = "textures a b persist a\nstartgroup\nshaders a\nendgroup\n";
    assert!(matches!(
        parse_pipeline(too_many_textures),
        Err(EffectError::Limit {
            what: "textures",
            ..
        })
    ));
    let empty_textures = "textures\nstartgroup\nshaders a\nendgroup\n";
    assert!(matches!(
        parse_pipeline(empty_textures),
        Err(EffectError::InvalidValue {
            field: "textures",
            ..
        })
    ));
    let bad_output = "startgroup\nshaders a\noutput_texture c\nendgroup\n";
    assert!(matches!(
        parse_pipeline(bad_output),
        Err(EffectError::InvalidValue {
            field: "output_texture",
            ..
        })
    ));
}

#[test]
fn parses_crlf_and_handles_distinct_events() {
    let text = "startgroup\r\nshaders a\r\nanimation_start user:hello_1\r\nendgroup\r\n";
    let pipeline = parse_pipeline(text).expect("crlf");
    assert_eq!(
        pipeline.groups[0].animation.start_events,
        vec![Event::User("hello_1".to_owned())]
    );
    for event in [Event::Bell, Event::FocusIn, Event::FocusOut] {
        assert_eq!(Event::parse(&event.to_string()), Ok(event));
    }
    assert!(Event::parse("user:a b").is_err());
}

#[test]
fn error_display_is_readable() {
    let error = parse_pipeline("bogus\n").unwrap_err();
    let message = error.to_string();
    assert!(message.contains("line 1"), "{message}");
    assert!(message.contains("bogus"), "{message}");
}
