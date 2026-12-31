// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-frame effect inputs, uniform packing and process output selection.
//!
//! # Colour space assumptions
//!
//! The effect chain renders into textures using the target surface format.
//! When that format is an sRGB variant (for example `Rgba8UnormSrgb` or
//! `Bgra8UnormSrgb`) the GPU linearises texels on sample and encodes on write,
//! so WGSL math runs in linear light. With a non-sRGB format values are read
//! and written as stored. Cursor colours are passed through unchanged; the
//! caller should supply them in the same space it expects the shader to use.

mod color;
mod effect_frame;
mod output;
mod pack;

pub use color::{premultiply, srgb8_to_linear, unpremultiply};
pub use effect_frame::EffectFrame;
pub use output::EffectOutput;
pub use pack::{FX_DATA_BYTES, FX_DATA_SLOT_STRIDE, pack_fx_data};

#[cfg(test)]
mod tests;
