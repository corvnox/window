// SPDX-License-Identifier: GPL-3.0-or-later

//! New tab creation with inherited grid size and colors.

use crate::app::state::AppState;
use crate::app::state::Tab;
use crate::error::WindowError;
use crate::session_bridge::SessionBridge;

impl AppState {
    pub(crate) fn new_tab(&mut self) -> Result<(), WindowError> {
        let (cols, rows) = self.active_tab().active_session()?.size();
        let scrollback_lines = self.scrollback_lines;
        let session = SessionBridge::spawn_with_colors(
            cols,
            rows,
            scrollback_lines,
            self.config.theme.terminal_colors(),
        )?;
        let tab_id = self.next_tab_id;
        self.next_tab_id = self.next_tab_id.saturating_add(1);
        self.tabs.push(Tab::new(
            tab_id,
            session,
            format!("Tab {}", self.tabs.len() + 1),
        ));
        self.active = self.tabs.len() - 1;
        self.touch_activity();
        self.refresh_title();
        self.dirty = true;
        Ok(())
    }
}
