// SPDX-License-Identifier: GPL-3.0-or-later

//! Builder helpers for accessibility snapshots.

use super::rect::A11yRect;
use super::snapshot::A11ySnapshot;

impl A11ySnapshot {
    /// Sets the focused pane index of the active tab.
    #[must_use]
    pub const fn with_active_pane(mut self, active_pane: usize) -> Self {
        self.active_pane = active_pane;
        self
    }

    /// Sets the window bounds.
    #[must_use]
    pub const fn with_window_bounds(mut self, bounds: A11yRect) -> Self {
        self.window_bounds = Some(bounds);
        self
    }

    /// Sets the tab strip bounds.
    #[must_use]
    pub const fn with_tab_list_bounds(mut self, bounds: A11yRect) -> Self {
        self.tab_list_bounds = Some(bounds);
        self
    }

    /// Sets the active tab-panel content bounds.
    #[must_use]
    pub const fn with_content_bounds(mut self, bounds: A11yRect) -> Self {
        self.content_bounds = Some(bounds);
        self
    }

    /// Sets bounds for the active tab's panes in pane order.
    #[must_use]
    pub fn with_pane_bounds(mut self, bounds: impl IntoIterator<Item = A11yRect>) -> Self {
        self.pane_bounds = bounds.into_iter().collect();
        self
    }

    /// Sets additional host control labels.
    #[must_use]
    pub fn with_controls(mut self, controls: impl IntoIterator<Item = String>) -> Self {
        self.controls = controls.into_iter().collect();
        self
    }

    /// Sets the IME composition status text.
    #[must_use]
    pub fn with_ime_status(mut self, status: impl Into<String>) -> Self {
        self.ime_status = Some(status.into());
        self
    }

    /// Sets the notification center summary text.
    #[must_use]
    pub fn with_notifications(mut self, summary: impl Into<String>) -> Self {
        self.notifications = Some(summary.into());
        self
    }
}
