// SPDX-License-Identifier: GPL-3.0-or-later

//! Recent activity tracking and bell attention clearing.

use std::time::{Duration, Instant};

use crate::app::state::AppState;

/// Recent PTY/input activity keeps the short poll interval alive.
const RECENT_ACTIVITY_WINDOW: Duration = Duration::from_millis(250);

impl AppState {
    pub(crate) fn touch_activity(&mut self) {
        self.last_activity = Some(Instant::now());
    }

    /// Whether a pane/input activity occurred within the short-poll window.
    #[must_use]
    pub fn recently_active(&self, now: Instant) -> bool {
        self.last_activity.is_some_and(|activity| {
            now.checked_duration_since(activity)
                .is_some_and(|elapsed| elapsed <= RECENT_ACTIVITY_WINDOW)
        })
    }

    pub(crate) fn clear_active_attention(&mut self) {
        if self.active_tab_mut().events.clear_attention() {
            self.window.request_user_attention(None);
        }
    }
}
