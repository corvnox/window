// SPDX-License-Identifier: GPL-3.0-or-later
//
// Cheap separable Gaussian blur (five linear-sampled taps = nine-tap kernel)
// applied horizontally and vertically to premultiplied scene colors. One or
// two passes are selected by the host; the uniforms carry the axis direction.

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

struct BlurGlobals {
    direction: vec2<f32>,
    pad: vec2<f32>,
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

@group(0) @binding(0) var src_texture: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;
@group(1) @binding(0) var<uniform> blur: BlurGlobals;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let dims = textureDimensions(src_texture);
    let texel = vec2<f32>(1.0 / f32(dims.x), 1.0 / f32(dims.y));
    let offset = blur.direction * texel;
    var acc = textureSample(src_texture, src_sampler, in.uv) * 0.2270270270;
    acc += textureSample(src_texture, src_sampler, in.uv + offset * 1.3846153846) * 0.3162162162;
    acc += textureSample(src_texture, src_sampler, in.uv - offset * 1.3846153846) * 0.3162162162;
    acc += textureSample(src_texture, src_sampler, in.uv + offset * 3.2307692308) * 0.0702702703;
    acc += textureSample(src_texture, src_sampler, in.uv - offset * 3.2307692308) * 0.0702702703;
    return acc;
}
