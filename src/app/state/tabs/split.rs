// SPDX-License-Identifier: GPL-3.0-or-later

//! Active pane splitting and layout/grid resynchronization.

use crate::app::state::AppState;
use crate::app::state::app_state::grid_for;
use crate::app::state::graphics::new_store;
use crate::error::WindowError;
use crate::panes::{Axis, PaneId};
use crate::session_bridge::SessionBridge;

impl AppState {
    pub(crate) fn split(&mut self, axis: Axis) -> Result<(), WindowError> {
        let size = self.window.inner_size();
        let metrics = self.metrics;
        let chrome = self.chrome.clone();
        let scrollback_lines = self.scrollback_lines;
        let colors = self.config.theme.terminal_colors();
        let content = chrome.content_rect(size.width, size.height);
        let tab = self.active_tab_mut();
        let active = tab.layout.active();
        let new_id = PaneId::new(tab.next_pane);
        tab.next_pane = tab.next_pane.saturating_add(1);
        tab.layout
            .split(active, new_id, axis, 0.5)
            .map_err(|error| WindowError::Session(error.to_string()))?;
        tab.layout
            .set_active(new_id)
            .map_err(|error| WindowError::Session(error.to_string()))?;
        tab.clear_selection();
        let rects = tab.layout.rects(content.width, content.height);
        let rect = rects
            .iter()
            .find(|(id, _)| *id == new_id)
            .map(|(_, rect)| *rect)
            .ok_or_else(|| WindowError::Session("new pane missing from layout".to_owned()))?;
        let inner = chrome.pane_inner_rect(rect, true);
        let (cols, rows) = grid_for(metrics, inner.width, inner.height);
        let session = SessionBridge::spawn_with_colors(cols, rows, scrollback_lines, colors)?;
        tab.sessions.insert(new_id, session);
        tab.graphics.insert(new_id, new_store());
        for (id, rect) in rects {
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
