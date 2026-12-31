// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab close and activation index calculations.

use crate::app::state::AppState;
use crate::workspace::tabs::can_close_tab;

impl AppState {
    /// Closes the tab at `index`, keeping the active index valid.
    ///
    /// Pinned tabs are protected when `[tabs].pin_blocks_close` is set;
    /// closing the only remaining unpinned tab requests application exit.
    pub(crate) fn close_tab_at(&mut self, index: usize) {
        let Some(tab) = self.tabs.get(index) else {
            return;
        };
        if !can_close_tab(tab.pinned, &self.config.tabs) {
            self.ws_notify("tab is pinned; unpin to close");
            return;
        }
        let id = tab.id;
        match active_after_close(self.tabs.len(), self.active, index) {
            Some(active) => {
                self.tabs.remove(index);
                self.workspace.forget_tab(id);
                self.active = active;
                self.refresh_title();
                self.ws_maybe_save_restore();
                self.dirty = true;
            }
            None => self.should_exit = true,
        }
    }
}

/// Computes the new active index after closing `closing` out of `count` tabs,
/// or `None` when the last remaining tab was closed and the window should exit.
#[must_use]
pub(super) fn active_after_close(count: usize, active: usize, closing: usize) -> Option<usize> {
    if count <= 1 || closing >= count {
        return None;
    }
    let remaining = count - 1;
    Some(if closing < active {
        active - 1
    } else {
        active.min(remaining - 1)
    })
}

/// Computes the tab to activate for a click, or `None` when out of range.
#[must_use]
pub(super) fn activation_target(clicked: usize, count: usize) -> Option<usize> {
    (clicked < count).then_some(clicked)
}
