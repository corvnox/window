// SPDX-License-Identifier: GPL-3.0-or-later

//! Group progress, loop counting and reverse handling.

use crate::effects::pipeline::ReverseMode;

use super::group_state::GroupState;

impl GroupState {
    pub(super) fn recompute(&mut self, now_ms: u64) {
        let elapsed = now_ms.saturating_sub(self.started_at_ms);
        self.elapsed_ms = elapsed;
        self.elapsed_seconds = elapsed as f32 / 1000.0;
        let (base, loops_completed) = match self.duration_ms {
            None => (1.0_f64, 0),
            Some(0) => (1.0_f64, 0),
            Some(duration) => {
                let total = elapsed as f64 / f64::from(duration);
                if self.animation.loops > 0 {
                    let loops = f64::from(self.animation.loops);
                    let completed = total >= loops;
                    let value = if completed { 1.0 } else { total.fract() };
                    let count = total.floor().min(loops) as u32;
                    (value, count)
                } else {
                    let count = total.floor().min(f64::from(u32::MAX)) as u32;
                    (total.fract(), count)
                }
            }
        };
        self.reversed = match self.animation.reverse {
            ReverseMode::No => false,
            ReverseMode::Yes => true,
            ReverseMode::AfterMs(ms) => elapsed >= u64::from(ms),
        };
        let directed = if self.reversed { 1.0 - base } else { base };
        self.raw_progress = directed as f32;
        self.progress = self.animation.curve.apply(self.raw_progress);
        self.loops_completed = loops_completed;
    }
}
