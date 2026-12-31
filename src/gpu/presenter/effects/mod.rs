// SPDX-License-Identifier: GPL-3.0-or-later

//! Effects pipeline stage owned by the GPU presenter.
//!
//! Loads and compiles the configured effect chains lazily from
//! [`crate::config::EffectsConfig`], rebuilds them when the effects configuration changes and
//! keeps the GPU work off the hot path when effects are disabled or no
//! pipeline is configured.

mod apply;
mod stage;
mod warnings;

#[cfg(test)]
mod tests;

pub(crate) use stage::EffectStage;
