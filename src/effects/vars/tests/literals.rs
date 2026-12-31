// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::vars::*;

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
