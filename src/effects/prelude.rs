// SPDX-License-Identifier: GPL-3.0-or-later

//! WGSL prelude prepended to every external/user shader.
//!
//! The prelude defines the uniform data, textures, sampler, fullscreen vertex
//! shader and the `@fragment` wrapper that calls the user entry point:
//!
//! ```wgsl
//! fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32>
//! ```
//!
//! * `color` is the current chain input sampled at `uv`, converted to straight
//!   RGBA (the compositor scene and effect textures store premultiplied RGBA).
//! * `pos` is the fragment position in pixels (`uv * fx.viewport_size_pixels`).
//! * `uv` is in `0..1` with the origin at the top-left of the window.
//!
//! `effect_main` receives straight-alpha RGBA and must return straight-alpha
//! RGBA; the wrapper converts the result back to premultiplied RGBA before
//! writing the target so transparency, window opacity and the final present
//! pass keep working unchanged. Effects that add light (glow, sparks) should
//! raise the output alpha so the emission remains visible over a translucent
//! background.
//!
//! The prelude also exposes `fx: FxData` and the bindings `fx_backbuffer`,
//! `fx_a`, `fx_b`, `fx_persist` plus `fx_sampler`. The texture bindings hold
//! premultiplied RGBA in the target colour space; helper functions
//! `fx_sample_backbuffer`, `fx_sample_a`, `fx_sample_b` and `fx_sample_persist`
//! sample those textures with clamped coordinates and unpremultiply them to
//! straight RGBA. `fx_unpremultiply` and `fx_premultiply` are exposed for
//! direct texture sampling.
//!
//! `FxData` layout (128 bytes, uniform alignment 16, matches the host packing
//! documented in [`crate::effects::runtime::frame`]):
//!
//! ```text
//! offset  size  field
//!      0     8  viewport_size_pixels
//!      8     4  timestamp
//!     12     4  animation_progress
//!     16     4  animation_elapsed
//!     20    12  padding
//!     32    16  cursor_color
//!     48    16  cursor_trail_color
//!     64     8  mouse_pos
//!     72     8  padding
//!     80    16  cursor_trail_edge
//!     96    16  cursor_trail_prev_edge
//!    112     4  cursor_trail_change_time
//!    116    12  padding
//! ```
//!
//! Time fields (`timestamp`, `animation_elapsed`,
//! `cursor_trail_change_time`) are seconds. `viewport_size_pixels` and
//! `mouse_pos` are pixels. The host does not force a colour space: when the
//! target format is sRGB, sampling linearises and writes encode back to sRGB,
//! so shader math happens in linear light; with a non-sRGB format values are
//! used as stored.

/// Complete WGSL prelude, including the `@fragment` wrapper calling
/// `effect_main`.
pub const PRELUDE: &str = r#"// Corvnox effects prelude (GPL-3.0-or-later)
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
"#;

/// Prepends [`PRELUDE`] to a user WGSL shader body.
#[must_use]
pub fn compose_shader(user_wgsl: &str) -> String {
    let mut out = String::with_capacity(PRELUDE.len() + user_wgsl.len() + 2);
    out.push_str(PRELUDE);
    if !PRELUDE.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(user_wgsl);
    if !user_wgsl.ends_with('\n') {
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests;
