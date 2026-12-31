// SPDX-License-Identifier: GPL-3.0-or-later

//! Presentation of the configured effects configuration and scheduler.

use crate::config::EffectsConfig;
use crate::effects::EffectEvent;

use super::super::scene::TEXTURE_FORMAT;
use super::state::GpuPresenter;

impl GpuPresenter {
    /// Applies an effects configuration, rebuilding the effect chain only on
    /// actual changes.
    pub fn apply_effects_config(&mut self, config: &EffectsConfig) {
        let size = (self.surface.config.width, self.surface.config.height);
        self.effects.apply_config(
            &self.surface.device,
            &self.surface.queue,
            TEXTURE_FORMAT,
            size,
            config,
        );
    }

    /// Whether a compiled effects chain is loaded.
    #[must_use]
    pub fn has_effects(&self) -> bool {
        self.effects.has_effects()
    }

    /// Whether any effect group is currently animating.
    #[must_use]
    pub fn effects_active(&self) -> bool {
        self.effects.is_active()
    }

    /// Earliest effects scheduler deadline in milliseconds.
    #[must_use]
    pub fn effects_deadline_ms(&self) -> Option<u64> {
        self.effects.deadline_ms()
    }

    /// Forwards an animation event to the effects scheduler.
    pub fn effects_event(&mut self, now_ms: u64, event: &EffectEvent) {
        self.effects.handle_event(now_ms, event);
    }
}
