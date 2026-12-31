// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::vars::*;

#[test]
fn parses_vector_constructors() {
    assert_eq!(
        parse_var_value(VarType::Vec2, "float2(1.0, 2.0)"),
        Ok(VarValue::Vec2([1.0, 2.0]))
    );
    assert_eq!(
        parse_var_value(VarType::Vec3, "vec3(0.75, 0.92, 1.0)"),
        Ok(VarValue::Vec3([0.75, 0.92, 1.0]))
    );
    assert_eq!(
        parse_var_value(VarType::Vec4, "vec4<f32>(0, 0.25, 0.5, 1)"),
        Ok(VarValue::Vec4([0.0, 0.25, 0.5, 1.0]))
    );
    assert!(parse_var_value(VarType::Vec3, "float3(1.0, 2.0)").is_err());
    assert!(parse_var_value(VarType::Vec3, "float2(1.0, 2.0, 3.0)").is_err());
    assert!(parse_var_value(VarType::Vec3, "float3(1.0, 2.0, inf)").is_err());
    assert!(parse_var_value(VarType::Vec2, "vec2 1 2").is_err());
    assert!(parse_var_value(VarType::Vec2, "vec2(1,2)extra").is_err());
}

#[test]
fn parses_all_type_aliases() {
    for token in ["float", "f32"] {
        assert_eq!(VarType::parse(token), Some(VarType::Float));
    }
    for token in ["int", "i32"] {
        assert_eq!(VarType::parse(token), Some(VarType::Int));
    }
    for token in ["uint", "u32"] {
        assert_eq!(VarType::parse(token), Some(VarType::Uint));
    }
    assert_eq!(VarType::parse("bool"), Some(VarType::Bool));
    for token in ["float2", "vec2"] {
        assert_eq!(VarType::parse(token), Some(VarType::Vec2));
    }
    for token in ["float3", "vec3"] {
        assert_eq!(VarType::parse(token), Some(VarType::Vec3));
    }
    for token in ["float4", "vec4"] {
        assert_eq!(VarType::parse(token), Some(VarType::Vec4));
    }
    assert_eq!(VarType::parse("vec5"), None);
}
