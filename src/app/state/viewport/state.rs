// SPDX-License-Identifier: GPL-3.0-or-later

//! AppState wheel scrolling and live-bottom reset.

use corvnox_kernel::MouseMode;

use crate::app::state::AppState;
use crate::error::WindowError;

use super::wheel::accumulate_wheel;

impl AppState {
    /// Handles vertical wheel input without quantizing touchpad pixel deltas.
    ///
    /// Returns `false` when the terminal reports mouse input or is on the
    /// alternate screen, so the caller forwards the wheel to the PTY.
    pub(crate) fn scroll_viewport_delta(&mut self, delta_lines: f64) -> Result<bool, WindowError> {
        let tab = self.active_tab();
        let active = tab.layout.active();
        let session = tab.active_session()?;
        let terminal = session.pane().terminal();
        if !matches!(terminal.modes().mouse_mode(), MouseMode::Off)
            || terminal.screen().alt_active()
        {
            return Ok(false);
        }
        let max = terminal.screen().scrollback_len();
        let current = tab.scroll_offset(active);
        let remainder = tab.wheel_remainders.get(&active).copied().unwrap_or(0.0);
        let (next, remainder) = accumulate_wheel(remainder, delta_lines, current, max);
        let tab = self.active_tab_mut();
        if remainder == 0.0 {
            tab.wheel_remainders.remove(&active);
        } else {
            tab.wheel_remainders.insert(active, remainder);
        }
        if next != current {
            tab.set_scroll_offset(active, next);
            tab.clear_selection();
            tab.mark_dirty(active);
            self.dirty = true;
            self.touch_activity();
        }
        Ok(true)
    }

    /// Returns the active pane to the live bottom and marks it dirty.
    pub(crate) fn reset_active_scroll(&mut self) {
        self.cancel_scrollbar_drag();
        let tab = self.active_tab_mut();
        let active = tab.layout.active();
        tab.wheel_remainders.remove(&active);
        if tab.scroll_offset(active) != 0 {
            tab.set_scroll_offset(active, 0);
            tab.clear_selection();
            tab.mark_dirty(active);
            self.dirty = true;
        }
    }
}
