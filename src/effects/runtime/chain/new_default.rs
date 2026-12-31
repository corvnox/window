// SPDX-License-Identifier: GPL-3.0-or-later

//! Default chain constructor.

use crate::effects::loader::LoadedEffects;

use super::constants::DEFAULT_STEP_MS;
use super::effect_chain::EffectChain;

impl EffectChain {
    /// Builds a chain using the default 8 ms animation step.
    #[must_use]
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        effects: &LoadedEffects,
    ) -> Self {
        Self::new_with_step(
            device,
            queue,
            format,
            width,
            height,
            effects,
            DEFAULT_STEP_MS,
        )
    }
}
