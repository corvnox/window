// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::error::EffectError;
use crate::effects::pipeline::*;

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
