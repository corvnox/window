// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::vars::*;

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
