// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn prelude_declares_contract_types_and_bindings() {
    for fragment in [
        "struct FxData {",
        "viewport_size_pixels: vec2<f32>",
        "timestamp: f32",
        "animation_progress: f32",
        "animation_elapsed: f32",
        "cursor_color: vec4<f32>",
        "cursor_trail_color: vec4<f32>",
        "mouse_pos: vec2<f32>",
        "cursor_trail_edge: vec4<f32>",
        "cursor_trail_prev_edge: vec4<f32>",
        "cursor_trail_change_time: f32",
        "@group(0) @binding(0) var<uniform> fx: FxData;",
        "var fx_sampler: sampler;",
        "var fx_backbuffer: texture_2d<f32>;",
        "var fx_a: texture_2d<f32>;",
        "var fx_b: texture_2d<f32>;",
        "var fx_persist: texture_2d<f32>;",
        "fn fx_sample_backbuffer(uv: vec2<f32>) -> vec4<f32>",
        "fn fx_sample_a(uv: vec2<f32>) -> vec4<f32>",
        "fn fx_sample_b(uv: vec2<f32>) -> vec4<f32>",
        "fn fx_sample_persist(uv: vec2<f32>) -> vec4<f32>",
        "fn fx_unpremultiply(color: vec4<f32>) -> vec4<f32>",
        "fn fx_premultiply(color: vec4<f32>) -> vec4<f32>",
        "@vertex",
        "fn fx_vs_main(",
        "@fragment",
        "fn fx_fs_main(",
        "effect_main(color, pos, uv)",
        "fx_unpremultiply(textureSample(fx_backbuffer",
        "fx_premultiply(effect_main(color, pos, uv))",
    ] {
        assert!(PRELUDE.contains(fragment), "missing: {fragment}");
    }
}

#[test]
fn prelude_fx_data_fields_are_in_layout_order() {
    let fields = [
        "viewport_size_pixels: vec2<f32>",
        "timestamp: f32",
        "animation_progress: f32",
        "animation_elapsed: f32",
        "cursor_color: vec4<f32>",
        "cursor_trail_color: vec4<f32>",
        "mouse_pos: vec2<f32>",
        "cursor_trail_edge: vec4<f32>",
        "cursor_trail_prev_edge: vec4<f32>",
        "cursor_trail_change_time: f32",
    ];
    let struct_start = PRELUDE.find("struct FxData").expect("FxData");
    let struct_end = PRELUDE[struct_start..].find('}').expect("FxData end") + struct_start;
    let body = &PRELUDE[struct_start..struct_end];
    let mut previous = 0;
    for field in fields {
        let position = body.find(field).expect(field);
        assert!(position >= previous, "{field} out of order");
        previous = position;
    }
    assert_eq!(PRELUDE.matches("_fx_pad").count(), 7);
}

#[test]
fn compose_shader_places_user_code_after_prelude() {
    let user = "fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32> {\n    return color;\n}";
    let composed = compose_shader(user);
    assert!(composed.starts_with(PRELUDE));
    assert!(composed.ends_with("}\n"));
    let prelude_end = composed.find(user).expect("user source present");
    assert!(prelude_end >= PRELUDE.len());
    assert!(composed[..prelude_end].contains("@fragment"));
}

#[test]
fn compose_shader_is_idempotent_for_trailing_newlines() {
    let user = "fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32> { return color; }\n";
    let composed = compose_shader(user);
    assert!(composed.ends_with('\n'));
    assert!(!composed.ends_with("\n\n"));
}
