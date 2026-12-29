// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded streaming search across terminal scrollback.

use std::collections::VecDeque;

use corvnox_kernel::{CellWidth, Screen};
use corvnox_types::CellPos;

use super::{ScreenSource, SelectionSource};

pub(crate) const MAX_QUERY_BYTES: usize = 256;
const MAX_MATCHES: usize = 2048;

type Point = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SearchMatch {
    pub(crate) start: Point,
    pub(crate) end: Point,
}

pub(crate) struct SearchLocation {
    pub(crate) offset: usize,
    pub(crate) start: Point,
    pub(crate) end: Point,
}

impl SearchMatch {
    pub(crate) fn locate(self, screen: &Screen) -> Option<SearchLocation> {
        let size = screen.size();
        let limit = screen.scrollback_len();
        let total = limit.saturating_add(size.rows);

        if screen.alt_active()
            || size.rows == 0
            || size.cols == 0
            || self.start.0 >= total
            || self.end.0 >= total
            || self.start.1 >= size.cols
            || self.end.1 >= size.cols
        {
            return None;
        }

        let desired_top = self.start.0.saturating_sub(size.rows / 2);
        let offset = limit.saturating_sub(desired_top);
        let top = limit - offset;
        let start = (self.start.0 - top, self.start.1);

        let end = if self.end.0 - top >= size.rows {
            (size.rows - 1, size.cols - 1)
        } else {
            (self.end.0 - top, self.end.1)
        };

        Some(SearchLocation { offset, start, end })
    }
}

#[derive(Default)]
pub(crate) struct SearchResults {
    pub(crate) matches: Vec<SearchMatch>,
    pub(crate) total: usize,
}

pub(crate) fn valid_query(query: &str) -> bool {
    !query.is_empty() && query.len() <= MAX_QUERY_BYTES && !query.chars().any(char::is_control)
}

struct Matcher {
    pattern: Vec<char>,
    failure: Vec<usize>,
    matched: usize,
    positions: VecDeque<Point>,
}

impl Matcher {
    fn new(query: &str) -> Self {
        let pattern: Vec<char> = query.chars().collect();
        let mut failure = vec![0; pattern.len()];

        for i in 1..pattern.len() {
            let mut j = failure[i - 1];

            while j > 0 && pattern[i] != pattern[j] {
                j = failure[j - 1];
            }

            if pattern[i] == pattern[j] {
                j += 1;
            }

            failure[i] = j;
        }

        let positions = VecDeque::with_capacity(pattern.len());

        Self {
            pattern,
            failure,
            matched: 0,
            positions,
        }
    }

    fn reset_line(&mut self) {
        self.matched = 0;
        self.positions.clear();
    }

    fn push(&mut self, character: char, start: Point, end: Point) -> Option<SearchMatch> {
        if self.positions.len() == self.pattern.len() {
            self.positions.pop_front();
        }

        self.positions.push_back(start);

        while self.matched > 0 && character != self.pattern[self.matched] {
            self.matched = self.failure[self.matched - 1];
        }

        if character == self.pattern[self.matched] {
            self.matched += 1;
        }

        if self.matched != self.pattern.len() {
            return None;
        }

        self.matched = self.failure[self.matched - 1];

        Some(SearchMatch {
            start: *self.positions.front()?,
            end,
        })
    }
}

pub(crate) fn find(screen: &Screen, query: &str) -> SearchResults {
    if !valid_query(query) || screen.alt_active() {
        return SearchResults::default();
    }

    let size = screen.size();
    let limit = screen.scrollback_len();
    let mut matcher = Matcher::new(query);
    let mut recent = VecDeque::new();
    let mut total = 0usize;
    let mut previous = None;

    for absolute in 0..limit.saturating_add(size.rows) {
        let (offset, row) = if absolute < limit {
            (limit - absolute, 0)
        } else {
            (0, absolute - limit)
        };

        let source = ScreenSource::with_offset(screen, offset);
        let mut right = size.cols;

        while right > 0
            && source
                .cell(CellPos::new(row, right - 1))
                .is_none_or(|cell| cell.is_blank())
        {
            right -= 1;
        }

        for col in 0..right {
            let pos = CellPos::new(row, col);

            let width = match source.cell(pos) {
                Some(cell) => cell.width(),
                None => CellWidth::Narrow,
            };

            if width == CellWidth::Continuation {
                continue;
            }

            let end_col = if width == CellWidth::Wide {
                (col + 1).min(size.cols - 1)
            } else {
                col
            };

            let text = source.cell_text(pos).unwrap_or(" ");

            for character in text.chars() {
                if let Some(hit) = matcher.push(character, (absolute, col), (absolute, end_col))
                    && previous != Some(hit)
                {
                    if recent.len() == MAX_MATCHES {
                        recent.pop_front();
                    }

                    recent.push_back(hit);
                    previous = Some(hit);
                    total = total.saturating_add(1);
                }
            }
        }

        if !source.row_wrapped(row) {
            matcher.reset_line();
        }
    }

    SearchResults {
        matches: recent.into_iter().collect(),
        total,
    }
}

#[derive(Clone, Copy)]
pub(crate) enum SearchDirection {
    Older,
    Newer,
}

#[derive(Default)]
pub(crate) struct SearchState {
    query: String,
    results: Option<SearchResults>,
    current: usize,
}

impl SearchState {
    pub(crate) fn query(&self) -> &str {
        &self.query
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

    pub(crate) fn navigate(
        &mut self,
        screen: &Screen,
        direction: SearchDirection,
    ) -> Option<SearchLocation> {
        if self.results.is_none() {
            let results = find(screen, &self.query);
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

#[cfg(test)]
mod tests {
    use super::*;
    use corvnox_kernel::{Terminal, TerminalConfig};

    #[test]
    fn search_state_navigates_and_invalidates() {
        let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
        terminal.feed_str("foo\r\nfoo");

        let mut state = SearchState::default();
        assert!(state.append("foo"));
        assert_eq!(state.status(), "Enter to search");

        assert!(
            state
                .navigate(terminal.screen(), SearchDirection::Older,)
                .is_some()
        );

        assert_eq!(state.status(), "2/2");

        let _ = state.navigate(terminal.screen(), SearchDirection::Older);
        assert_eq!(state.status(), "1/2");

        let _ = state.navigate(terminal.screen(), SearchDirection::Newer);
        assert_eq!(state.status(), "2/2");

        assert!(state.backspace());
        assert_eq!(state.query(), "fo");
        assert_eq!(state.status(), "Enter to search");
    }

    #[test]
    fn search_state_rejects_invalid_input() {
        let mut state = SearchState::default();

        assert!(!state.append("\n"));
        assert!(!state.append(&"x".repeat(MAX_QUERY_BYTES + 1)));
        assert!(state.append("España"));
        assert_eq!(state.query(), "España");
        assert!(state.backspace());
        assert_eq!(state.query(), "Españ");
    }

    #[test]
    fn finds_history_and_live_text() {
        let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
        terminal.feed_str("old hit\r\nmiddle\r\nnew hit");

        let results = find(terminal.screen(), "hit");

        assert_eq!(results.total, 2);
        assert_eq!(results.matches[0].start, (0, 4));
        assert_eq!(results.matches[1].start, (2, 4));

        let first = results.matches[0].locate(terminal.screen()).unwrap();
        assert_eq!(first.offset, 1);
        assert_eq!(first.start, (0, 4));
        assert_eq!(first.end, (0, 6));

        let last = results.matches[1].locate(terminal.screen()).unwrap();
        assert_eq!(last.offset, 0);
        assert_eq!(last.start, (1, 4));
    }

    #[test]
    fn searches_across_soft_wrapped_rows() {
        let mut terminal = Terminal::new(TerminalConfig::new(4, 3));
        terminal.feed_str("abcdef");

        let found = find(terminal.screen(), "cde");

        assert_eq!(found.total, 1);
        assert_eq!(found.matches[0].start, (0, 2));
        assert_eq!(found.matches[0].end, (1, 0));
    }

    #[test]
    fn hard_line_breaks_stop_matches() {
        let mut terminal = Terminal::new(TerminalConfig::new(4, 3));
        terminal.feed_str("ab\r\ncd");

        assert_eq!(find(terminal.screen(), "bc").total, 0);
    }

    #[test]
    fn unicode_matches_include_wide_cells() {
        let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
        terminal.feed_str("A中B");

        let found = find(terminal.screen(), "中");

        assert_eq!(found.total, 1);
        assert_eq!(found.matches[0].start, (0, 1));
        assert_eq!(found.matches[0].end, (0, 2));
    }

    #[test]
    fn finds_overlapping_matches() {
        let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
        terminal.feed_str("aaaaa");

        assert_eq!(find(terminal.screen(), "aa").total, 4);
    }

    #[test]
    fn rejects_invalid_queries_and_alternate_screen() {
        let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
        terminal.feed_str("secret");

        assert!(!valid_query(""));
        assert!(!valid_query("a\nb"));
        assert!(!valid_query(&"a".repeat(MAX_QUERY_BYTES + 1)));

        terminal.feed_str("\x1b[?1049hsecret");

        assert_eq!(find(terminal.screen(), "secret").total, 0);
    }

    #[test]
    fn retains_recent_matches_with_bounded_memory() {
        let mut config = TerminalConfig::new(8, 2);
        config.scrollback_lines = MAX_MATCHES + 10;
        let mut terminal = Terminal::new(config);
        terminal.feed_str(&"x\r\n".repeat(MAX_MATCHES + 3));

        let results = find(terminal.screen(), "x");

        assert_eq!(results.total, MAX_MATCHES + 3);
        assert_eq!(results.matches.len(), MAX_MATCHES);
        assert_eq!(results.matches[0].start, (3, 0));
    }

    #[test]
    fn search_invalidation_drops_old_coordinates_after_output() {
        let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
        terminal.feed_str("old hit\r\nnew hit");
        let mut search = SearchState::default();
        assert!(search.append("hit"));
        let _ = search.navigate(terminal.screen(), SearchDirection::Older);
        terminal.feed_str("\r\nthird hit");
        search.invalidate();
        assert_eq!(search.status(), "Enter to search");
        let _ = search.navigate(terminal.screen(), SearchDirection::Older);
        assert_eq!(search.status(), "3/3");
    }
}
