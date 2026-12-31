// SPDX-License-Identifier: GPL-3.0-or-later

//! Exited pane cleanup and remaining-pane resize propagation.

use crate::app::state::AppState;
use crate::app::state::app_state::grid_for;
use crate::error::WindowError;
use crate::panes::PaneId;

impl AppState {
    pub(crate) fn close_exited_pane(
        &mut self,
        tab_index: usize,
        pane: PaneId,
    ) -> Result<(), WindowError> {
        let Some(tab) = self.tabs.get(tab_index) else {
            return Ok(());
        };
        if !tab.sessions.contains_key(&pane) {
            return Ok(());
        }
        if tab.sessions.len() <= 1 {
            if self.tabs.len() <= 1 {
                if !self.smoke || self.smoke_seen {
                    self.should_exit = true;
                }
            } else {
                self.close_tab_at(tab_index);
            }
            return Ok(());
        }
        let size = self.window.inner_size();
        let metrics = self.metrics;
        let chrome = self.chrome.clone();
        let content = chrome.content_rect(size.width, size.height);
        let tab = &mut self.tabs[tab_index];
        let Some(next_active) = tab.layout.close(pane) else {
            if self.tabs.len() <= 1 {
                if !self.smoke || self.smoke_seen {
                    self.should_exit = true;
                }
            } else {
                self.close_tab_at(tab_index);
            }
            return Ok(());
        };
        tab.sessions.remove(&pane);
        tab.surfaces.remove(&pane);
        tab.graphics.remove(&pane);
        tab.scrollbacks.remove(&pane);
        tab.wheel_remainders.remove(&pane);
        tab.events.remove_pane(pane);
        self.workspace.forget_pane(tab.id, pane);
        tab.dirty_panes.remove(&pane);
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
        self.touch_activity();
        self.dirty = true;
        Ok(())
    }
}
