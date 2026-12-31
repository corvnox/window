// SPDX-License-Identifier: GPL-3.0-or-later

//! AppState effect clock, event emission and scheduling accessors.

use std::time::{Duration, Instant};

use crate::app::state::AppState;
use crate::effects::EffectEvent;

use super::event::user_effect_event;

impl AppState {
    /// Monotonic effects clock `(milliseconds, seconds)` since state creation.
    pub(crate) fn effects_now(&self) -> (u64, f32) {
        let elapsed = self.effect_epoch.elapsed();
        let millis = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
        (millis, elapsed.as_secs_f32())
    }

    /// Emits an animation event to the loaded effect chain.
    pub(crate) fn emit_effect_event(&mut self, event: &EffectEvent) {
        if !self.gpu.has_effects() {
            return;
        }
        let (now_ms, _) = self.effects_now();
        self.gpu.effects_event(now_ms, event);
    }

    /// Emits `user:<name>` to the effect chain, returning `false` for invalid
    /// names or when effects are not loaded.
    pub fn emit_user_effect_event(&mut self, name: &str) -> bool {
        let Some(event) = user_effect_event(name) else {
            return false;
        };
        if !self.gpu.has_effects() {
            return false;
        }
        self.emit_effect_event(&event);
        true
    }

    /// Whether any effect animation group is currently active.
    #[must_use]
    pub fn effects_active(&self) -> bool {
        self.gpu.effects_active()
    }

    /// Next instant at which the effect scheduler needs a frame.
    #[must_use]
    pub fn effects_deadline(&self) -> Option<Instant> {
        let millis = self.gpu.effects_deadline_ms()?;
        self.effect_epoch.checked_add(Duration::from_millis(millis))
    }
}
