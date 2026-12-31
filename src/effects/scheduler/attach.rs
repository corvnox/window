// SPDX-License-Identifier: GPL-3.0-or-later

//! Attached-group mirroring.

use super::schedule::Scheduler;

impl Scheduler {
    pub(super) fn propagate_attach(&mut self, now_ms: u64) {
        for index in 0..self.states.len() {
            let Some(prev_index) = self.states[index].attach_to else {
                continue;
            };
            let (prev_active, prev_started) = {
                let prev = &self.states[prev_index];
                (prev.active, prev.started_at_ms)
            };
            if prev_active {
                let needs_sync =
                    !self.states[index].active || self.states[index].started_at_ms != prev_started;
                if needs_sync {
                    self.states[index].active = true;
                    self.states[index].started_at_ms = prev_started;
                    self.states[index].deadline_ms = None;
                    self.states[index].recompute(now_ms);
                }
            } else if self.states[index].active {
                self.states[index].deactivate();
            }
        }
    }
}
