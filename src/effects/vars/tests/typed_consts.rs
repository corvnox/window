// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::vars::*;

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
