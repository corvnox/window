// SPDX-License-Identifier: GPL-3.0-or-later

//! AppState accessibility snapshot and tree builders.

use crate::app::state::AppState;
use crate::app::state::events;
use crate::panes::PaneId;
use crate::ui::accessibility::{A11ySnapshot, AccessibilityTree, build};
use crate::workspace::a11y_bridge::{AtspiTree, map_tree};

use super::snapshot::{A11yView, snapshot_from};

impl AppState {
    /// Builds an accessibility snapshot of the current window contents.
    #[must_use]
    pub fn a11y_snapshot(&self) -> A11ySnapshot {
        let size = self.window.inner_size();
        let tab = self.active_tab();
        let pane_ids: Vec<PaneId> = tab.layout.panes().collect();
        let active_pane_id = tab.layout.active();
        let active_pane = pane_ids
            .iter()
            .position(|id| *id == active_pane_id)
            .unwrap_or(0);
        let title = self.window_title();
        let meta: Vec<(&str, usize)> = self
            .tabs
            .iter()
            .map(|entry| (entry.title.as_str(), entry.sessions.len()))
            .collect();
        let content = self.chrome.content_rect(size.width, size.height);
        let visible_rects = tab.layout.visible_rects(content.width, content.height);
        let extra_status = events::a11y_details(&tab.events, active_pane_id);
        let (cols, rows) = self.grid_size();
        let controls = self.ws_a11y_controls();
        let ime_status = self
            .config
            .a11y
            .include_ime
            .then_some(self.workspace.ime_status.as_deref())
            .flatten();
        let notifications = self.ws_notifications_summary();
        let view = A11yView {
            title: &title,
            tabs: &meta,
            active_tab: self.active,
            active_pane,
            active_pane_id,
            pane_count: pane_ids.len(),
            cols,
            rows,
            chrome: self.chrome.clone(),
            width: size.width,
            height: size.height,
            visible_rects: &visible_rects,
            extra_status: extra_status.as_deref(),
            controls: &controls,
            ime_status,
            notifications: notifications.as_deref(),
        };
        snapshot_from(&view)
    }

    /// Builds the deterministic accessibility tree for the current window.
    #[must_use]
    pub fn a11y_tree(&self) -> AccessibilityTree {
        build(&self.a11y_snapshot())
    }

    /// Maps the accessibility tree to the dependency-free AT-SPI bridge seam
    /// when `[a11y].atspi_bridge` is enabled.
    #[must_use]
    pub fn atspi_snapshot(&self) -> Option<AtspiTree> {
        self.config
            .a11y
            .atspi_bridge
            .then(|| map_tree(&self.a11y_tree()))
    }
}
