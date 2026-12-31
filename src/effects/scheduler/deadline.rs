// SPDX-License-Identifier: GPL-3.0-or-later

//! Group auto-stop deadline calculation.

use crate::effects::pipeline::StopCondition;

use super::group_state::GroupState;

impl GroupState {
    pub(super) fn compute_deadline(&self) -> Option<u64> {
        if self.attach_to.is_some() {
            return None;
        }
        let mut deadline = match &self.animation.stop {
            StopCondition::AfterMs(ms) => Some(self.started_at_ms.saturating_add(u64::from(*ms))),
            _ => None,
        };
        if self.animation.loops > 0
            && let Some(duration) = self.duration_ms
        {
            let total = u64::from(duration).saturating_mul(u64::from(self.animation.loops));
            let loop_deadline = self.started_at_ms.saturating_add(total);
            deadline = Some(match deadline {
                Some(current) => current.min(loop_deadline),
                None => loop_deadline,
            });
        }
        deadline
    }
}
