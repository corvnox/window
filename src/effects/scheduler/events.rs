// SPDX-License-Identifier: GPL-3.0-or-later

//! Time ticking and event handling.

use crate::effects::pipeline::{Event, StopCondition};

use super::schedule::Scheduler;

impl Scheduler {
    /// Advances time to `now_ms`, applying auto-stops and attach mirroring.
    /// Returns `true` when any group is active afterwards.
    pub fn tick(&mut self, now_ms: u64) -> bool {
        self.now_ms = now_ms;
        for state in &mut self.states {
            if state.active
                && state.attach_to.is_none()
                && let Some(deadline) = state.deadline_ms
                && now_ms >= deadline
            {
                state.deactivate();
            }
        }
        self.propagate_attach(now_ms);
        for state in &mut self.states {
            if state.active {
                state.recompute(now_ms);
            }
        }
        self.is_active()
    }

    /// Applies an animation event at `now_ms`.
    pub fn handle_event(&mut self, now_ms: u64, event: &Event) {
        self.tick(now_ms);
        for state in &mut self.states {
            let should_stop = state.active
                && state.attach_to.is_none()
                && matches!(
                    &state.animation.stop,
                    StopCondition::OnEvent(stop_event) if stop_event == event
                );
            if should_stop {
                state.deactivate();
            }
        }
        for state in &mut self.states {
            if state.attach_to.is_some() {
                continue;
            }
            let toggles = state.animation.toggle_events.contains(event);
            if toggles {
                if state.active {
                    state.deactivate();
                } else {
                    state.activate(now_ms);
                }
            }
            let starts = state.animation.start_events.contains(event);
            if starts {
                state.activate(now_ms);
            }
        }
        self.propagate_attach(now_ms);
        for state in &mut self.states {
            if state.active {
                state.recompute(now_ms);
            }
        }
    }
}
