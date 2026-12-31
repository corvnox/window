// SPDX-License-Identifier: GPL-3.0-or-later

//! Wake-up deadline calculation for active groups.

use crate::effects::pipeline::ReverseMode;

use super::schedule::Scheduler;

impl Scheduler {
    /// Earliest millisecond timestamp at which the scheduler needs attention:
    /// an animation frame step, auto-stop deadline or reverse threshold.
    #[must_use]
    pub fn next_deadline_ms(&self) -> Option<u64> {
        let mut next: Option<u64> = None;
        let mut consider = |candidate: u64| {
            if candidate > self.now_ms {
                next = Some(match next {
                    Some(current) => current.min(candidate),
                    None => candidate,
                });
            }
        };
        for state in &self.states {
            if !state.active {
                continue;
            }
            if let Some(deadline) = state.deadline_ms {
                consider(deadline);
            }
            if let Some(duration) = state.duration_ms
                && duration > 0
            {
                let dur = u64::from(duration);
                let loops = state.animation.loops;
                let timeline_end = if loops > 0 {
                    Some(
                        state
                            .started_at_ms
                            .saturating_add(dur.saturating_mul(u64::from(loops))),
                    )
                } else {
                    None
                };
                if timeline_end.is_none_or(|end| self.now_ms < end) {
                    let step = u64::from(state.animation.step_ms.unwrap_or(1).max(1));
                    let elapsed = self.now_ms.saturating_sub(state.started_at_ms);
                    let next_step = state
                        .started_at_ms
                        .saturating_add((elapsed / step).saturating_add(1).saturating_mul(step));
                    consider(next_step);
                }
            }
            if let ReverseMode::AfterMs(ms) = state.animation.reverse {
                consider(state.started_at_ms.saturating_add(u64::from(ms)));
            }
        }
        next
    }
}
