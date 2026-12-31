// SPDX-License-Identifier: GPL-3.0-or-later

//! Startup restore of saved tab/pane metadata into live sessions.

use std::collections::HashMap;

use crate::app::state::AppState;
use crate::app::state::Tab;
use crate::app::state::graphics::new_store;
use crate::error::WindowError;
use crate::panes::{PaneId, PaneLayout};
use crate::workspace::restore::{default_state_path, load_state};

use super::spawn::spawn_restored;

impl AppState {
    /// Restores bounded tab/pane metadata on startup when enabled.
    pub(crate) fn ws_restore_startup(&mut self) -> Result<(), WindowError> {
        if !self.config.restore.enabled {
            return Ok(());
        }
        let Some(path) = default_state_path() else {
            return Ok(());
        };
        let Some(state) = load_state(&path, &self.config.restore) else {
            return Ok(());
        };
        let (cols, rows) = self.active_tab().active_session()?.size();
        let scrollback = self.scrollback_lines;
        let colors = self.config.theme.terminal_colors();
        let mut next_id = self.next_tab_id.max(1);
        let mut tabs = Vec::new();
        for snapshot in state.tabs {
            let pane_count = snapshot.panes.len().max(1);
            let pane_ids: Vec<PaneId> = (1..=pane_count)
                .map(|index| PaneId::new(index as u64))
                .collect();
            let layout = snapshot
                .layout
                .as_ref()
                .and_then(|shape| shape.to_layout(&pane_ids))
                .unwrap_or_else(|| PaneLayout::new(PaneId::new(1)));
            let ordered: Vec<PaneId> = layout.panes().collect();
            let mut sessions = HashMap::new();
            let mut graphics = HashMap::new();
            let mut next_pane = 2u64;
            for (index, pane) in ordered.iter().enumerate() {
                next_pane = next_pane.max(pane.get().saturating_add(1));
                let cwd = self
                    .config
                    .restore
                    .restore_cwd
                    .then(|| snapshot.panes.get(index).and_then(|p| p.cwd.clone()))
                    .flatten();
                let session = spawn_restored(cols, rows, scrollback, colors, cwd.as_deref())?;
                sessions.insert(*pane, session);
                graphics.insert(*pane, new_store());
            }
            let first = ordered.first().copied().unwrap_or(PaneId::new(1));
            let Some(first_session) = sessions.remove(&first) else {
                continue;
            };
            let title = snapshot
                .manual_title
                .clone()
                .unwrap_or_else(|| snapshot.title.clone());
            let tab_id = next_id;
            next_id = next_id.saturating_add(1);
            let mut tab = Tab::new(tab_id, first_session, title);
            tab.layout = layout;
            tab.sessions = sessions;
            tab.graphics = graphics;
            tab.next_pane = next_pane;
            tab.pinned = snapshot.pinned;
            tab.manual_title = snapshot.manual_title;
            tab.title_from_event = tab.manual_title.is_some();
            tab.mark_all_dirty();
            tabs.push(tab);
        }
        if tabs.is_empty() {
            return Ok(());
        }
        self.tabs = tabs;
        self.next_tab_id = next_id;
        self.active = state.active_tab.min(self.tabs.len() - 1);
        self.workspace.blocks.clear();
        self.refresh_title();
        let size = self.window.inner_size();
        self.resize(size.width, size.height)?;
        Ok(())
    }
}
