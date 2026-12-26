struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

struct Globals {
    alpha: f32,
    premultiply: f32,
    pad0: f32,
    pad1: f32,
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

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@group(1) @binding(0) var<uniform> globals: Globals;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let color = textureSample(screen_texture, screen_sampler, in.uv);
    // Straight RGB for post-multiplied surfaces; premultiplied RGB when the
    // surface composites premultiplied alpha. The output alpha stays 1.0 and
    // the pipeline blend preserves the clear alpha (= window opacity).
    let scale = mix(1.0, globals.alpha, globals.premultiply);
    return vec4<f32>(color.rgb * scale, 1.0);
}

@fragment
fn fs_overlay(in: VertexOut) -> @location(0) vec4<f32> {
    let color = textureSample(screen_texture, screen_sampler, in.uv);
    // Premultiplied output color with straight-alpha source-over blending.
    let scale = mix(1.0, globals.alpha, globals.premultiply);
    return vec4<f32>(color.rgb * color.a * scale, color.a);
}
