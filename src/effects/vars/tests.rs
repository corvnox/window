// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn parses_scalar_var_types() {
    assert_eq!(
        parse_var_value(VarType::Float, " 1.25 "),
        Ok(VarValue::Float(1.25))
    );
    assert_eq!(
        parse_var_value(VarType::Float, "-0.5"),
        Ok(VarValue::Float(-0.5))
    );
    assert_eq!(parse_var_value(VarType::Int, "-42"), Ok(VarValue::Int(-42)));
    assert_eq!(parse_var_value(VarType::Uint, "42"), Ok(VarValue::Uint(42)));
    assert_eq!(
        parse_var_value(VarType::Bool, "true"),
        Ok(VarValue::Bool(true))
    );
    assert_eq!(
        parse_var_value(VarType::Bool, "false"),
        Ok(VarValue::Bool(false))
    );
}

#[test]
fn rejects_bad_scalar_values() {
    assert!(parse_var_value(VarType::Float, "NaN").is_err());
    assert!(parse_var_value(VarType::Float, "inf").is_err());
    assert!(parse_var_value(VarType::Float, "-inf").is_err());
    assert!(parse_var_value(VarType::Float, "abc").is_err());
    assert!(parse_var_value(VarType::Float, "").is_err());
    assert!(parse_var_value(VarType::Int, "1.5").is_err());
    assert!(parse_var_value(VarType::Int, "999999999999").is_err());
    assert!(parse_var_value(VarType::Uint, "-1").is_err());
    assert!(parse_var_value(VarType::Bool, "yes").is_err());
}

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

#[test]
fn renders_wgsl_literals() {
    assert_eq!(VarValue::Float(1.0).to_wgsl(), "1.0");
    assert_eq!(VarValue::Float(0.32).to_wgsl(), "0.32");
    assert_eq!(VarValue::Float(-2.0).to_wgsl(), "-2.0");
    assert_eq!(VarValue::Int(-3).to_wgsl(), "-3");
    assert_eq!(VarValue::Uint(5).to_wgsl(), "5u");
    assert_eq!(VarValue::Bool(true).to_wgsl(), "true");
    assert_eq!(VarValue::Vec2([1.0, 2.5]).to_wgsl(), "vec2<f32>(1.0, 2.5)");
    assert_eq!(
        VarValue::Vec3([0.0, 0.5, 1.0]).to_wgsl(),
        "vec3<f32>(0.0, 0.5, 1.0)"
    );
    assert_eq!(
        VarValue::Vec4([0.0, 0.25, 0.5, 1.0]).to_wgsl(),
        "vec4<f32>(0.0, 0.25, 0.5, 1.0)"
    );
    assert_eq!(format_wgsl_f32(3.0), "3.0");
    assert_eq!(format_wgsl_f32(1.5), "1.5");
}

#[test]
fn var_map_replaces_and_preserves_order() {
    let mut map = VarMap::new();
    assert!(map.is_empty());
    assert_eq!(map.insert("A".to_owned(), VarValue::Float(1.0)), None);
    assert_eq!(map.insert("B".to_owned(), VarValue::Int(2)), None);
    assert_eq!(
        map.insert("A".to_owned(), VarValue::Float(3.0)),
        Some(VarValue::Float(1.0))
    );
    assert_eq!(map.len(), 2);
    let names: Vec<&str> = map.iter().map(|(name, _)| name).collect();
    assert_eq!(names, vec!["A", "B"]);
    assert_eq!(map.get("A"), Some(&VarValue::Float(3.0)));
    assert_eq!(map.get("missing"), None);
}

#[test]
fn substitutes_typed_consts_and_preserves_comments() {
    let mut vars = VarMap::new();
    vars.insert("WIDTH".to_owned(), VarValue::Float(2.5));
    vars.insert("COUNT".to_owned(), VarValue::Int(7));
    vars.insert("MASK".to_owned(), VarValue::Uint(9));
    vars.insert("ENABLED".to_owned(), VarValue::Bool(true));
    vars.insert("COLOR".to_owned(), VarValue::Vec3([0.1, 0.2, 0.3]));
    let source = concat!(
        "const WIDTH: f32 = 1.0; // keep comment\n",
        "const COUNT: i32 = 1;\n",
        "const MASK: u32 = 1u;\n",
        "const ENABLED: bool = false;\n",
        "const COLOR: vec3<f32> = vec3<f32>(0.0, 0.0, 0.0);\n",
        "const UNTOUCHED: f32 = 4.0;\n",
        "let not_const = 1.0;\n",
        "// const WIDTH: f32 = 9.0;\n",
        "fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32> {\n",
        "    return color + vec4<f32>(WIDTH, f32(COUNT), uv.x, pos.x);\n",
        "}\n",
    );
    let result = substitute_vars(source, &vars);
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert!(
        result
            .wgsl
            .contains("const WIDTH: f32 = 2.5; // keep comment")
    );
    assert!(result.wgsl.contains("const COUNT: i32 = 7;"));
    assert!(result.wgsl.contains("const MASK: u32 = 9u;"));
    assert!(result.wgsl.contains("const ENABLED: bool = true;"));
    assert!(
        result
            .wgsl
            .contains("const COLOR: vec3<f32> = vec3<f32>(0.1, 0.2, 0.3);")
    );
    assert!(result.wgsl.contains("const UNTOUCHED: f32 = 4.0;"));
    assert!(result.wgsl.contains("let not_const = 1.0;"));
    assert!(result.wgsl.contains("// const WIDTH: f32 = 9.0;"));
    assert_eq!(
        result.applied,
        vec!["WIDTH", "COUNT", "MASK", "ENABLED", "COLOR"]
    );
}

#[test]
fn substitution_reports_type_mismatch_and_leaves_line() {
    let mut vars = VarMap::new();
    vars.insert("VALUE".to_owned(), VarValue::Float(1.0));
    let source = "const VALUE: i32 = 5;\nconst OTHER: f32 = 1.0;\n";
    let result = substitute_vars(source, &vars);
    assert!(result.applied.is_empty());
    assert_eq!(result.warnings.len(), 1);
    assert!(result.warnings[0].contains("VALUE"));
    assert!(result.wgsl.contains("const VALUE: i32 = 5;"));
    assert!(result.wgsl.contains("const OTHER: f32 = 1.0;"));
}

#[test]
fn substitution_handles_crlf_and_missing_newline() {
    let mut vars = VarMap::new();
    vars.insert("X".to_owned(), VarValue::Float(3.0));
    let result = substitute_vars("const X: f32 = 1.0;\r\n// tail", &vars);
    assert_eq!(result.wgsl, "const X: f32 = 3.0;\r\n// tail");
    let result = substitute_vars("const X: f32 = 1.0;", &vars);
    assert_eq!(result.wgsl, "const X: f32 = 3.0;");
}

#[test]
fn substitution_supports_vec_aliases_and_ignores_untyped_consts() {
    let mut vars = VarMap::new();
    vars.insert("C".to_owned(), VarValue::Vec2([1.0, 2.0]));
    let source = "const C: vec2f = vec2f(0.0, 0.0);\nconst D = 1.0;\nconst E: i32 = 2 ;\n";
    let result = substitute_vars(source, &vars);
    assert!(
        result
            .wgsl
            .contains("const C: vec2f = vec2<f32>(1.0, 2.0);")
    );
    assert!(result.wgsl.contains("const D = 1.0;"));
    assert_eq!(result.applied, vec!["C"]);
}
