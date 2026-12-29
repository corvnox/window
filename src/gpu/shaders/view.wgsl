// SPDX-License-Identifier: GPL-3.0-or-later
//
// Straight-alpha view compositor: uploads sample straight RGBA and output
// premultiplied color with One / OneMinusSrcAlpha blending so glyphs and
// explicit cell backgrounds stay opaque while transparent background pixels
// reveal the cleared window background.

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOut {
    var positions = array<vec2<f32>, 4>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, -1.0),
        vec2<f32>(-1.0, 1.0),
        vec2<f32>(1.0, 1.0),
    );
    var uvs = array<vec2<f32>, 4>(
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
    );
    let order = array<u32, 6>(0u, 1u, 2u, 2u, 1u, 3u);
    let i = order[index];
    var out: VertexOut;
    out.position = vec4<f32>(positions[i], 0.0, 1.0);
    out.uv = uvs[i];
    return out;
}

@group(0) @binding(0) var view_texture: texture_2d<f32>;
@group(0) @binding(1) var view_sampler: sampler;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let color = textureSample(view_texture, view_sampler, in.uv);
    return vec4<f32>(color.rgb * color.a, color.a);
}
