// SPDX-License-Identifier: GPL-3.0-or-later

//! Search open state, invalidation and query updates.

use crate::app::state::AppState;
use crate::ui::search::SearchState;

use super::layout::SearchLayout;

impl AppState {
    pub(crate) fn search_open(&self) -> bool {
        self.history_search.is_some()
    }

    pub(crate) fn search_layout(&self) -> Option<SearchLayout> {
        SearchLayout::new(self.active_pane_inner_rect()?, self.scale)
    }

    pub(crate) fn toggle_search(&mut self) {
        if self.search_open() {
            self.close_search();
            return;
        }
        self.overlays.close_all();
        self.active_tab_mut().clear_selection();
        let search = &self.config.search;
        self.history_search = Some(SearchState::with_defaults(
            search.default_case_sensitive,
            search.default_whole_word,
            search.max_matches,
        ));
        self.mark_search_dirty();
    }

    pub(crate) fn close_search(&mut self) {
        if self.history_search.take().is_some() {
            self.mark_search_dirty();
        }
    }

    pub(crate) fn invalidate_search(&mut self) {
        if let Some(state) = self.history_search.as_mut() {
            state.invalidate();
            self.mark_search_dirty();
        }
    }

    pub(crate) fn mark_search_dirty(&mut self) {
        let tab = self.active_tab_mut();
        let pane = tab.layout.active();
        tab.mark_dirty(pane);
        self.dirty = true;
    }

    pub(crate) fn search_append(&mut self, text: &str) {
        if self
            .history_search
            .as_mut()
            .is_some_and(|state| state.append(text))
        {
            self.mark_search_dirty();
        }
    }
}
