// SPDX-License-Identifier: GPL-3.0-or-later

//! GPU effect chain: offscreen ping-pong textures, guarded pipelines and
//! per-frame command encoding.
//!
//! The chain does not know about the swapchain, window opacity or UI
//! configuration. The compositor passes the scene texture view and a
//! [`EffectFrame`], encodes the active groups into its command encoder and
//! presents [`EffectOutput::view`].
//!
//! Texture roles:
//!
//! * `fx_backbuffer` is the current chain input: the external scene texture on
//!   the first pass, then the previous pass output.
//! * `fx_a` and `fx_b` are ping-pong scratch textures (default output).
//! * `fx_persist` keeps its contents between frames until a resize.
//! * When a pass writes to a texture, that texture is bound to a 1x1 dummy in
//!   the same pass; if the current input was the same texture it is copied to
//!   the other scratch texture first so reads remain valid.

mod accessors;
mod bind_group;
mod compile_effects;
mod compiled;
mod constants;
mod construct;
mod control;
mod effect_chain;
mod encode;
mod new_default;
mod offscreen;
mod offscreen_ops;
mod pass;
mod plan;
mod process;
mod source;

pub use effect_chain::EffectChain;

#[cfg(test)]
mod tests;
