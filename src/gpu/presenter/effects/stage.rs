// SPDX-License-Identifier: GPL-3.0-or-later

//! Effect stage state and runtime accessors.

use crate::config::EffectsConfig;
use crate::effects::{EffectChain, EffectEvent, EffectFrame, EffectOutput};

/// Owns the optional compiled effect chain and its applied configuration.
#[derive(Default)]
pub(crate) struct EffectStage {
    pub(super) config: EffectsConfig,
    pub(super) applied: bool,
    pub(super) size: (u32, u32),
    pub(super) chain: Option<EffectChain>,
}

impl EffectStage {
    /// Whether the configuration can load any effect chain.
    #[must_use]
    pub(crate) fn config_enabled(config: &EffectsConfig) -> bool {
        config.enabled && !config.shaders.is_empty()
    }

    /// Whether a compiled chain is loaded.
    #[must_use]
    pub(crate) const fn has_effects(&self) -> bool {
        self.chain.is_some()
    }

    /// Whether the active chain has any active animation group.
    #[must_use]
    pub(crate) fn is_active(&self) -> bool {
        self.chain.as_ref().is_some_and(EffectChain::is_active)
    }

    /// Earliest scheduler deadline in chain milliseconds.
    #[must_use]
    pub(crate) fn deadline_ms(&self) -> Option<u64> {
        self.chain.as_ref().and_then(EffectChain::next_deadline_ms)
    }

    /// Forwards an animation event to the active chain.
    pub(crate) fn handle_event(&mut self, now_ms: u64, event: &EffectEvent) {
        if let Some(chain) = self.chain.as_mut() {
            chain.handle_event(now_ms, event);
        }
    }

    /// Runs active groups in `encoder`, or returns `None` when no chain is
    /// loaded.
    pub(crate) fn process<'a>(
        &'a mut self,
        encoder: &mut wgpu::CommandEncoder,
        scene: &'a wgpu::TextureView,
        frame: &EffectFrame,
    ) -> Option<EffectOutput<'a>> {
        self.chain
            .as_mut()
            .map(|chain| chain.process(encoder, scene, frame))
    }
}
