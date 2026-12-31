// SPDX-License-Identifier: GPL-3.0-or-later

//! Search navigation across history matches and option toggles.

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::ui::search::{SearchDirection, SearchOption};

impl AppState {
    pub(crate) fn navigate_search(
        &mut self,
        direction: SearchDirection,
    ) -> Result<(), WindowError> {
        let active = self.active;
        let Some(search) = self.history_search.as_mut() else {
            return Ok(());
        };
        let tab = &self.tabs[active];
        let offset = search.navigate(tab.active_session()?.pane().screen(), direction);
        if let Some(offset) = offset {
            let tab = self.active_tab_mut();
            let pane = tab.layout.active();
            tab.set_scroll_offset(pane, offset);
            tab.wheel_remainders.remove(&pane);
        }
        self.mark_search_dirty();
        self.touch_activity();
        Ok(())
    }

    pub(crate) fn toggle_search_option(&mut self, option: SearchOption) -> Result<(), WindowError> {
        let Some(search) = self.history_search.as_mut() else {
            return Ok(());
        };
        search.toggle(option);
        if search.query().is_empty() {
            self.mark_search_dirty();
        } else {
            self.navigate_search(SearchDirection::Older)?;
        }
        Ok(())
    }
}
