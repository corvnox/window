// SPDX-License-Identifier: GPL-3.0-or-later

//! wgpu runtime that executes loaded effect pipelines as post-processing.

mod chain;
mod compile;
pub mod frame;

pub use chain::EffectChain;
pub use frame::{
    EffectFrame, EffectOutput, FX_DATA_BYTES, FX_DATA_SLOT_STRIDE, pack_fx_data, premultiply,
    srgb8_to_linear, unpremultiply,
};
