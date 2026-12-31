// SPDX-License-Identifier: GPL-3.0-or-later

//! Group activation and deactivation transitions.

use super::group_state::GroupState;

impl GroupState {
    pub(super) fn activate(&mut self, now_ms: u64) {
        self.active = true;
        self.started_at_ms = now_ms;
        self.deadline_ms = self.compute_deadline();
        self.recompute(now_ms);
    }

    pub(super) fn deactivate(&mut self) {
        self.active = false;
        self.started_at_ms = 0;
        self.elapsed_ms = 0;
        self.progress = 0.0;
        self.raw_progress = 0.0;
        self.elapsed_seconds = 0.0;
        self.reversed = false;
        self.loops_completed = 0;
        self.deadline_ms = None;
    }
}
