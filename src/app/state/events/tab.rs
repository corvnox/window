// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-tab metadata accessors and attention state.

use crate::panes::PaneId;

use super::types::{PaneEvents, TabEvents};

impl TabEvents {
    pub(super) fn pane_mut(&mut self, pane: PaneId) -> &mut PaneEvents {
        self.panes.entry(pane).or_default()
    }

    /// Metadata for `pane`, if the pane has received any event.
    #[must_use]
    pub(crate) fn pane(&self, pane: PaneId) -> Option<&PaneEvents> {
        self.panes.get(&pane)
    }

    /// Drops metadata when a pane closes.
    pub(crate) fn remove_pane(&mut self, pane: PaneId) {
        self.panes.remove(&pane);
    }

    /// Whether a bell/attention request is pending for this tab.
    #[must_use]
    pub(crate) const fn attention(&self) -> bool {
        self.attention
    }

    /// Clears pending bell attention; returns whether it was set.
    pub(crate) fn clear_attention(&mut self) -> bool {
        let was = self.attention;
        self.attention = false;
        was
    }

    /// Latest bounded notification text for this tab.
    #[must_use]
    pub(crate) fn notification(&self) -> Option<&str> {
        self.notification.as_deref()
    }
}
