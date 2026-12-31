// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::pipeline::*;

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
