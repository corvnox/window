// SPDX-License-Identifier: GPL-3.0-or-later

//! Metrics, active grid size and smoke-mode completion accessors.

use std::time::Duration;

use corvnox_render::CellMetrics;

use crate::app::state::AppState;

impl AppState {
    /// Current cell metrics.
    #[must_use]
    pub const fn metrics(&self) -> CellMetrics {
        self.metrics
    }

    /// Current active grid size.
    #[must_use]
    pub fn grid_size(&self) -> (usize, usize) {
        if let Ok(session) = self.active_tab().active_session() {
            let (cols, rows) = session.size();
            (usize::from(cols), usize::from(rows))
        } else {
            (1, 1)
        }
    }

    /// Whether smoke mode has rendered a frame after seeing shell output.
    #[must_use]
    pub fn smoke_done(&self) -> bool {
        self.smoke && self.frames >= 2 && self.smoke_seen
    }

    /// Whether smoke mode exceeded its time budget.
    #[must_use]
    pub fn smoke_timed_out(&self) -> bool {
        self.smoke && self.smoke_started.elapsed() > Duration::from_secs(10)
    }
}
