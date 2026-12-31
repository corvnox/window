// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor blink phase, active state and frame wake scheduling.

use std::time::{Duration, Instant};

use crate::app::state::AppState;
use crate::config::{CursorStyle, MotionConfig};

/// Target interval between animated cursor frames.
const FRAME_INTERVAL_MS: u64 = 33;

/// Whether the configured cursor style animates for the given motion policy.
pub(crate) fn blink_animates(style: CursorStyle, blink: bool, motion: &MotionConfig) -> bool {
    let reduced = motion.respect_reduced_motion && motion.reduced;
    blink && !reduced && !matches!(style, CursorStyle::Steady)
}

/// Blink phase in `0.0..1.0` for an elapsed duration and period.
pub(crate) fn cursor_phase(elapsed_ms: u64, period_ms: u32, active: bool) -> f32 {
    if !active || period_ms == 0 {
        return 0.0;
    }
    (elapsed_ms % u64::from(period_ms)) as f32 / period_ms as f32
}

/// Next cursor animation wake instant while animation is active.
pub(crate) fn next_cursor_wake(now: Instant, active: bool) -> Option<Instant> {
    active.then(|| now + Duration::from_millis(FRAME_INTERVAL_MS))
}

impl AppState {
    /// Whether the active cursor configuration animates.
    pub(crate) fn cursor_animation_active(&self) -> bool {
        blink_animates(
            self.config.cursor.style,
            self.config.cursor.blink,
            &self.config.motion,
        )
    }

    /// Normalized cursor blink phase for the current frame.
    pub(crate) fn cursor_blink_phase(&self) -> f32 {
        let elapsed_ms = u64::try_from(self.effect_epoch.elapsed().as_millis()).unwrap_or(u64::MAX);
        cursor_phase(
            elapsed_ms,
            self.config.cursor.blink_period_ms,
            self.cursor_animation_active(),
        )
    }

    /// Next animation frame instant while the cursor animates.
    pub(crate) fn cursor_animation_deadline(&self) -> Option<Instant> {
        next_cursor_wake(Instant::now(), self.cursor_animation_active())
    }

    /// Earliest wake deadline across effects and cursor animation.
    pub(crate) fn animation_deadline(&self) -> Option<Instant> {
        match (self.effects_deadline(), self.cursor_animation_deadline()) {
            (Some(effects), Some(cursor)) => Some(effects.min(cursor)),
            (effects, cursor) => effects.or(cursor),
        }
    }
}
