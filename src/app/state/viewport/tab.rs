// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-tab scrollback offset storage accessors.

use crate::app::state::Tab;
use crate::panes::PaneId;

impl Tab {
    /// Returns the viewport scrollbar offset for `pane` (0 = bottom).
    pub(crate) fn scroll_offset(&self, pane: PaneId) -> usize {
        self.scrollbacks.get(&pane).copied().unwrap_or(0)
    }

    /// Sets the viewport offset for `pane`; zero drops the entry.
    pub(crate) fn set_scroll_offset(&mut self, pane: PaneId, offset: usize) {
        if offset == 0 {
            self.scrollbacks.remove(&pane);
        } else {
            self.scrollbacks.insert(pane, offset);
        }
    }
}
