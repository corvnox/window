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

mod compose;
mod wgsl;

pub use compose::compose_shader;
pub use wgsl::PRELUDE;

#[cfg(test)]
mod tests;
