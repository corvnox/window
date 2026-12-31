// SPDX-License-Identifier: GPL-3.0-or-later

//! Search highlights, navigation and status text.

use corvnox_kernel::Screen;

use super::find::find_with_limit;
use super::highlight::visible_highlights;
use super::state::SearchState;
use super::{SearchDirection, SearchHighlight};

impl SearchState {
    pub(crate) fn highlights(&self, screen: &Screen, offset: usize) -> Vec<SearchHighlight> {
        let Some(results) = &self.results else {
            return Vec::new();
        };
        if screen.alt_active() {
            return Vec::new();
        }
        let size = screen.size();
        let limit = screen.scrollback_len();
        visible_highlights(
            &results.matches,
            self.current,
            limit.saturating_sub(offset),
            size.rows,
            size.cols,
        )
    }

    pub(crate) fn navigate(
        &mut self,
        screen: &Screen,
        direction: SearchDirection,
    ) -> Option<usize> {
        if self.results.is_none() {
            let results = find_with_limit(screen, &self.query, self.options, self.max_matches);
            self.current = results.matches.len().saturating_sub(1);
            self.results = Some(results);
        } else if let Some(results) = &self.results
            && !results.matches.is_empty()
        {
            let len = results.matches.len();

            self.current = match direction {
                SearchDirection::Older => (self.current + len - 1) % len,
                SearchDirection::Newer => (self.current + 1) % len,
            };
        }

        self.results
            .as_ref()?
            .matches
            .get(self.current)?
            .locate(screen)
    }

    pub(crate) fn status(&self) -> String {
        match &self.results {
            None if self.query.is_empty() => "Type to search".into(),
            None => "Enter to search".into(),
            Some(results) if results.total == 0 => "No matches".into(),
            Some(results) => {
                let current = results.total - results.matches.len() + self.current + 1;

                let suffix = if results.total > results.matches.len() {
                    "*"
                } else {
                    ""
                };

                format!("{current}/{}{suffix}", results.total)
            }
        }
    }
}
