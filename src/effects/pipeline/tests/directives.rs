// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::error::EffectError;
use crate::effects::pipeline::*;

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
fn error_display_is_readable() {
    let error = parse_pipeline("bogus\n").unwrap_err();
    let message = error.to_string();
    assert!(message.contains("line 1"), "{message}");
    assert!(message.contains("bogus"), "{message}");
}
