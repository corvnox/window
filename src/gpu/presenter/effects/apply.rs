// SPDX-License-Identifier: GPL-3.0-or-later

//! Effects chain loading, resizing and configuration rebuilds.

use crate::config::EffectsConfig;
use crate::effects::{EffectChain, load_effects};

use super::stage::EffectStage;
use super::warnings::log_warnings;

impl EffectStage {
    /// Applies `config`, rebuilding the chain only when the configuration or
    /// the target size changed. Disabled/empty configurations drop the chain
    /// and perform no GPU work.
    pub(crate) fn apply_config(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        size: (u32, u32),
        config: &EffectsConfig,
    ) {
        let size = (size.0.max(1), size.1.max(1));
        if self.applied && self.config == *config && self.size == size {
            return;
        }
        self.config = config.clone();
        self.applied = true;
        self.size = size;
        self.chain = None;
        if !Self::config_enabled(config) {
            return;
        }
        let loaded = load_effects(config);
        if loaded.is_empty() {
            log_warnings(&loaded.warnings);
            return;
        }
        let mut warnings = loaded.warnings.clone();
        let chain = EffectChain::new_with_step(
            device,
            queue,
            format,
            size.0,
            size.1,
            &loaded,
            config.animation_step_ms,
        );
        warnings.extend(chain.warnings().iter().cloned());
        log_warnings(&warnings);
        self.chain = Some(chain);
    }

    /// Resizes the active chain, if any.
    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        let size = (width.max(1), height.max(1));
        self.size = size;
        if let Some(chain) = self.chain.as_mut() {
            chain.resize(size.0, size.1);
        }
    }
}
