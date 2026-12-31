// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab and active pane closing operations with pin rules and history cleanup.

use crate::app::state::AppState;
use crate::app::state::app_state::grid_for;
use crate::error::WindowError;
use crate::workspace::tabs::can_close_tab;

impl AppState {
    pub(crate) fn close_tab(&mut self) -> Result<(), WindowError> {
        let (id, pinned) = {
            let tab = self.active_tab();
            (tab.id, tab.pinned)
        };
        if !can_close_tab(pinned, &self.config.tabs) {
            self.ws_notify("tab is pinned; unpin to close");
            return Ok(());
        }
        if self.tabs.len() > 1 {
            self.tabs.remove(self.active);
            self.workspace.forget_tab(id);
            self.active = self.active.min(self.tabs.len() - 1);
            self.refresh_title();
            self.dirty = true;
        } else {
            self.should_exit = true;
        }
        Ok(())
    }

    pub(crate) fn close_pane(&mut self) -> Result<(), WindowError> {
        let size = self.window.inner_size();
        let metrics = self.metrics;
        let chrome = self.chrome.clone();
        let content = chrome.content_rect(size.width, size.height);
        let tab = self.active_tab_mut();
        let active = tab.layout.active();
        let tab_id = tab.id;
        if let Some(next_active) = tab.layout.close(active) {
            tab.sessions.remove(&active);
            tab.surfaces.remove(&active);
            tab.graphics.remove(&active);
            tab.scrollbacks.remove(&active);
            tab.wheel_remainders.remove(&active);
            tab.events.remove_pane(active);
            tab.dirty_panes.remove(&active);
            tab.layout
                .set_active(next_active)
                .map_err(|error| WindowError::Session(error.to_string()))?;
            tab.clear_selection();
            for (id, rect) in tab.layout.rects(content.width, content.height) {
                let inner = chrome.pane_inner_rect(rect, id == tab.layout.active());
                let (cols, rows) = grid_for(metrics, inner.width, inner.height);
                if let Some(session) = tab.sessions.get_mut(&id) {
                    session.resize(cols, rows)?;
                }
            }
            tab.mark_all_dirty();
            self.workspace.forget_pane(tab_id, active);
            self.touch_activity();
            self.dirty = true;
            Ok(())
        } else {
            self.close_tab()
        }
    }
}
