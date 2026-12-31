// SPDX-License-Identifier: GPL-3.0-or-later

//! Search next/previous and search-to-command-block jump actions.

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::ui::search::SearchDirection;

impl AppState {
    pub(super) fn ws_search_step(&mut self, newer: bool) -> Result<(), WindowError> {
        if !self.search_open() {
            self.toggle_search();
            return Ok(());
        }
        let direction = if newer {
            SearchDirection::Newer
        } else {
            SearchDirection::Older
        };
        self.navigate_search(direction)
    }

    pub(super) fn ws_jump_search_block(&mut self) -> Result<(), WindowError> {
        self.close_search();
        self.ws_select_block(false);
        self.ws_jump_block_prompt()
    }
}
