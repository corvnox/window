// SPDX-License-Identifier: GPL-3.0-or-later
//
// Internal glass composition: all three inputs are premultiplied RGBA. The
// blurred scene replaces the sharp scene only under chrome alpha, and the
// accumulated chrome layer is composited over that backdrop with source-over.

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

@group(0) @binding(0) var sharp_texture: texture_2d<f32>;
@group(0) @binding(1) var sharp_sampler: sampler;
@group(1) @binding(0) var blurred_texture: texture_2d<f32>;
@group(1) @binding(1) var blurred_sampler: sampler;
@group(2) @binding(0) var chrome_texture: texture_2d<f32>;
@group(2) @binding(1) var chrome_sampler: sampler;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let sharp = textureSample(sharp_texture, sharp_sampler, in.uv);
    let blurred = textureSample(blurred_texture, blurred_sampler, in.uv);
    let chrome = textureSample(chrome_texture, chrome_sampler, in.uv);
    let coverage = chrome.a;
    let backdrop = mix(sharp, blurred, coverage);
    return chrome + backdrop * (1.0 - coverage);
}
