// SPDX-License-Identifier: GPL-3.0-or-later
//
// Final presentation: reads the premultiplied offscreen scene, applies the
// global window opacity, converts back to straight RGB for post-multiplied or
// opaque surfaces, and encodes sRGB manually only when the swapchain format is
// not an sRGB format.

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

struct Globals {
    opacity: f32,
    premultiply: f32,
    encode_srgb: f32,
    pad: f32,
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

@group(0) @binding(0) var scene_texture: texture_2d<f32>;
@group(0) @binding(1) var scene_sampler: sampler;
@group(1) @binding(0) var<uniform> globals: Globals;

fn linear_to_srgb_channel(value: f32) -> f32 {
    let c = clamp(value, 0.0, 1.0);
    if (c <= 0.0031308) {
        return c * 12.92;
    }
    return 1.055 * pow(c, 1.0 / 2.4) - 0.055;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let color = textureSample(scene_texture, scene_sampler, in.uv);
    let alpha = clamp(color.a * globals.opacity, 0.0, 1.0);
    var rgb = color.rgb * globals.opacity;
    if (globals.premultiply < 0.5) {
        if (color.a > 0.0001) {
            rgb = color.rgb / color.a;
        } else {
            rgb = vec3<f32>(0.0);
        }
    }
    if (globals.encode_srgb > 0.5) {
        rgb = vec3<f32>(
            linear_to_srgb_channel(rgb.r),
            linear_to_srgb_channel(rgb.g),
            linear_to_srgb_channel(rgb.b),
        );
    }
    return vec4<f32>(rgb, alpha);
}
