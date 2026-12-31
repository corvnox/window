// SPDX-License-Identifier: GPL-3.0-or-later

//! Search query editing and option toggles.

use super::state::SearchState;
use super::{MAX_QUERY_BYTES, SearchOption, SearchOptions};

impl SearchState {
    pub(crate) fn with_defaults(
        case_sensitive: bool,
        whole_word: bool,
        max_matches: usize,
    ) -> Self {
        Self {
            options: SearchOptions {
                case_sensitive,
                whole_word,
            },
            max_matches: max_matches.max(1),
            ..Self::default()
        }
    }

    pub(crate) fn query(&self) -> &str {
        &self.query
    }

    pub(crate) fn options(&self) -> SearchOptions {
        self.options
    }

    pub(crate) fn toggle(&mut self, option: SearchOption) {
        match option {
            SearchOption::CaseSensitive => {
                self.options.case_sensitive = !self.options.case_sensitive
            }
            SearchOption::WholeWord => self.options.whole_word = !self.options.whole_word,
        }
        self.invalidate();
    }

    pub(crate) fn clear_query(&mut self) -> bool {
        if self.query.is_empty() {
            return false;
        }
        self.query.clear();
        self.invalidate();
        true
    }

    pub(crate) fn invalidate(&mut self) {
        self.results = None;
        self.current = 0;
    }

    pub(crate) fn append(&mut self, text: &str) -> bool {
        if text.is_empty()
            || text.chars().any(char::is_control)
            || self.query.len().saturating_add(text.len()) > MAX_QUERY_BYTES
        {
            return false;
        }

        self.query.push_str(text);
        self.invalidate();
        true
    }

    pub(crate) fn backspace(&mut self) -> bool {
        if self.query.pop().is_none() {
            return false;
        }

        self.invalidate();
        true
    }
}
