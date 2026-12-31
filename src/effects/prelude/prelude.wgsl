// SPDX-License-Identifier: GPL-3.0-or-later
// Corvnox effects prelude (GPL-3.0-or-later)
struct FxData {
    viewport_size_pixels: vec2<f32>,
    timestamp: f32,
    animation_progress: f32,
    animation_elapsed: f32,
    _fx_pad0: f32,
    _fx_pad1: f32,
    _fx_pad2: f32,
    cursor_color: vec4<f32>,
    cursor_trail_color: vec4<f32>,
    mouse_pos: vec2<f32>,
    _fx_pad3: vec2<f32>,
    cursor_trail_edge: vec4<f32>,
    cursor_trail_prev_edge: vec4<f32>,
    cursor_trail_change_time: f32,
    _fx_pad4: f32,
    _fx_pad5: f32,
    _fx_pad6: f32,
}

@group(0) @binding(0) var<uniform> fx: FxData;
@group(0) @binding(1) var fx_sampler: sampler;
@group(0) @binding(2) var fx_backbuffer: texture_2d<f32>;
@group(0) @binding(3) var fx_a: texture_2d<f32>;
@group(0) @binding(4) var fx_b: texture_2d<f32>;
@group(0) @binding(5) var fx_persist: texture_2d<f32>;

fn fx_unpremultiply(color: vec4<f32>) -> vec4<f32> {
    let alpha = clamp(color.a, 0.0, 1.0);
    if (alpha > 0.0001) {
        return vec4<f32>(color.rgb / alpha, alpha);
    }
    return vec4<f32>(0.0, 0.0, 0.0, alpha);
}

fn fx_premultiply(color: vec4<f32>) -> vec4<f32> {
    let alpha = clamp(color.a, 0.0, 1.0);
    let rgb = max(color.rgb, vec3<f32>(0.0));
    return vec4<f32>(rgb * alpha, alpha);
}

fn fx_sample_backbuffer(uv: vec2<f32>) -> vec4<f32> {
    return fx_unpremultiply(textureSample(
        fx_backbuffer,
        fx_sampler,
        clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)),
    ));
}

fn fx_sample_a(uv: vec2<f32>) -> vec4<f32> {
    return fx_unpremultiply(textureSample(
        fx_a,
        fx_sampler,
        clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)),
    ));
}

fn fx_sample_b(uv: vec2<f32>) -> vec4<f32> {
    return fx_unpremultiply(textureSample(
        fx_b,
        fx_sampler,
        clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)),
    ));
}

fn fx_sample_persist(uv: vec2<f32>) -> vec4<f32> {
    return fx_unpremultiply(textureSample(
        fx_persist,
        fx_sampler,
        clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)),
    ));
}

struct FxVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn fx_vs_main(@builtin(vertex_index) vertex_index: u32) -> FxVertexOutput {
    var output: FxVertexOutput;
    if (vertex_index == 0u) {
        output.position = vec4<f32>(-1.0, -1.0, 0.0, 1.0);
        output.uv = vec2<f32>(0.0, 1.0);
    } else if (vertex_index == 1u) {
        output.position = vec4<f32>(3.0, -1.0, 0.0, 1.0);
        output.uv = vec2<f32>(2.0, 1.0);
    } else {
        output.position = vec4<f32>(-1.0, 3.0, 0.0, 1.0);
        output.uv = vec2<f32>(0.0, -1.0);
    }
    return output;
}

@fragment
fn fx_fs_main(input: FxVertexOutput) -> @location(0) vec4<f32> {
    let uv = input.uv;
    let clamped_uv = clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0));
    let color = fx_unpremultiply(textureSample(fx_backbuffer, fx_sampler, clamped_uv));
    let pos = uv * fx.viewport_size_pixels;
    return fx_premultiply(effect_main(color, pos, uv));
}
