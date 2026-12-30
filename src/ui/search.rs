// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded streaming search across terminal scrollback.

use std::collections::VecDeque;
use std::ops::Range;

use corvnox_kernel::{CellWidth, Screen};
use corvnox_types::CellPos;

use super::{ScreenSource, Selection, SelectionSource};

pub(crate) const MAX_QUERY_BYTES: usize = 256;
const MAX_MATCHES: usize = 2048;

type Point = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SearchMatch {
    pub(crate) start: Point,
    pub(crate) end: Point,
}

impl SearchMatch {
    fn locate(self, screen: &Screen) -> Option<usize> {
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
        Some(limit.saturating_sub(desired_top))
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

/// Keep the original literal, case-sensitive behaviour by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct SearchOptions {
    pub(crate) case_sensitive: bool,
    pub(crate) whole_word: bool,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            case_sensitive: true,
            whole_word: false,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum SearchOption {
    CaseSensitive,
    WholeWord,
}

/// Locale-independent Unicode lowercase comparison (not full case folding or
/// normalization). Stream expansions without allocating temporary strings.
fn search_chars(character: char, case_sensitive: bool) -> impl Iterator<Item = char> {
    let lowercase = (!case_sensitive).then(|| {
        // Greek final sigma has the same case-insensitive meaning as sigma.
        (if character == 'ς' { 'σ' } else { character }).to_lowercase()
    });
    case_sensitive
        .then_some(character)
        .into_iter()
        .chain(lowercase.into_iter().flatten())
}

#[derive(Clone, Copy)]
struct Seen {
    start: Point,
    before_word: bool,
}

struct Matcher {
    pattern: Vec<char>,
    failure: Vec<usize>,
    matched: usize,
    positions: VecDeque<Seen>,
    whole_word: bool,
    previous_word: bool,
    pending: Option<SearchMatch>,
}

impl Matcher {
    fn new(query: &str, options: SearchOptions) -> Self {
        let pattern: Vec<char> = query
            .chars()
            .flat_map(|character| search_chars(character, options.case_sensitive))
            .collect();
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
            whole_word: options.whole_word,
            previous_word: false,
            pending: None,
        }
    }

    /// A hard line break supplies the right boundary of a pending word.
    fn finish_line(&mut self) -> Option<SearchMatch> {
        self.matched = 0;
        self.positions.clear();
        self.previous_word = false;
        self.pending.take()
    }

    fn push(
        &mut self,
        character: char,
        start: Point,
        end: Point,
        word: bool,
    ) -> Option<SearchMatch> {
        let finished = self.pending.take().filter(|_| !word);
        if self.positions.len() == self.pattern.len() {
            self.positions.pop_front();
        }

        self.positions.push_back(Seen {
            start,
            before_word: self.previous_word,
        });
        self.previous_word = word;

        while self.matched > 0 && character != self.pattern[self.matched] {
            self.matched = self.failure[self.matched - 1];
        }

        if character == self.pattern[self.matched] {
            self.matched += 1;
        }

        if self.matched != self.pattern.len() {
            return finished;
        }

        self.matched = self.failure[self.matched - 1];

        let first = *self.positions.front()?;
        let hit = SearchMatch {
            start: first.start,
            end,
        };
        if self.whole_word {
            if !first.before_word {
                self.pending = Some(hit);
            }
            // Only emit a match once the next character establishes its right
            // boundary. KMP still detects overlaps in a single pass.
            finished
        } else {
            Some(hit)
        }
    }
}

fn find(screen: &Screen, query: &str, options: SearchOptions) -> SearchResults {
    if !valid_query(query) || screen.alt_active() {
        return SearchResults::default();
    }

    let size = screen.size();
    let limit = screen.scrollback_len();
    let mut matcher = Matcher::new(query, options);
    let mut recent = VecDeque::new();
    let mut total = 0usize;
    let mut previous = None;
    let mut record = |hit: Option<SearchMatch>| {
        if let Some(hit) = hit
            && previous != Some(hit)
        {
            if recent.len() == MAX_MATCHES {
                recent.pop_front();
            }

            recent.push_back(hit);
            previous = Some(hit);
            total = total.saturating_add(1);
        }
    };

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
            // A word cell contains a letter, number or underscore. Combining
            // marks stored in the same terminal grapheme inherit that status.
            let word = options.whole_word
                && text
                    .chars()
                    .any(|character| character.is_alphanumeric() || character == '_');

            for character in text
                .chars()
                .flat_map(|character| search_chars(character, options.case_sensitive))
            {
                record(matcher.push(character, (absolute, col), (absolute, end_col), word));
            }
        }

        if !source.row_wrapped(row) {
            record(matcher.finish_line());
        }
    }
    record(matcher.finish_line());

    SearchResults {
        matches: recent.into_iter().collect(),
        total,
    }
}

/// A clipped, disjoint range of visible cells to paint. Active matches take
/// precedence, so overlapping matches never repaint the same cell twice.
pub(crate) struct SearchHighlight {
    pub(crate) selection: Selection,
    pub(crate) active: bool,
}

fn visible_range(hit: SearchMatch, top: usize, rows: usize, cols: usize) -> Option<Range<usize>> {
    if rows == 0 || cols == 0 || hit.start.1 >= cols || hit.end.1 >= cols {
        return None;
    }
    let bottom = top.checked_add(rows - 1)?;
    let start = hit.start.max((top, 0));
    let end = hit.end.min((bottom, cols - 1));
    if start > end {
        return None;
    }
    let start = (start.0 - top).checked_mul(cols)?.checked_add(start.1)?;
    let end = (end.0 - top)
        .checked_mul(cols)?
        .checked_add(end.1)?
        .checked_add(1)?;
    Some(start..end)
}

fn highlight(range: Range<usize>, cols: usize, active: bool) -> SearchHighlight {
    let last = range.end - 1;
    let mut selection = Selection::new();
    selection.begin(CellPos::new(range.start / cols, range.start % cols));
    selection.update(CellPos::new(last / cols, last % cols));
    selection.finish();
    SearchHighlight { selection, active }
}

fn visible_highlights(
    matches: &[SearchMatch],
    current: usize,
    top: usize,
    rows: usize,
    cols: usize,
) -> Vec<SearchHighlight> {
    let active = matches
        .get(current)
        .and_then(|hit| visible_range(*hit, top, rows, cols));
    let mut ranges: Vec<Range<usize>> = Vec::new();
    // Matches are stored in chronological (row-major start) order.
    for (index, hit) in matches.iter().enumerate() {
        if index == current {
            continue;
        }
        let Some(range) = visible_range(*hit, top, rows, cols) else {
            continue;
        };
        if let Some(last) = ranges.last_mut()
            && range.start <= last.end
        {
            last.end = last.end.max(range.end);
        } else {
            ranges.push(range);
        }
    }
    let mut highlights = Vec::with_capacity(ranges.len() + 2);
    for range in ranges {
        if let Some(active) = &active
            && range.start < active.end
            && range.end > active.start
        {
            if range.start < active.start {
                highlights.push(highlight(range.start..active.start, cols, false));
            }
            if range.end > active.end {
                highlights.push(highlight(active.end..range.end, cols, false));
            }
        } else {
            highlights.push(highlight(range, cols, false));
        }
    }
    if let Some(active) = active {
        highlights.push(highlight(active, cols, true));
    }
    highlights
}

#[derive(Clone, Copy)]
pub(crate) enum SearchDirection {
    Older,
    Newer,
}

#[derive(Default)]
pub(crate) struct SearchState {
    query: String,
    options: SearchOptions,
    results: Option<SearchResults>,
    current: usize,
}

impl SearchState {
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
    ) -> Option<usize> {
        if self.results.is_none() {
            let results = find(screen, &self.query, self.options);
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

    fn find_default(screen: &Screen, query: &str) -> SearchResults {
        find(screen, query, SearchOptions::default())
    }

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

        let results = find_default(terminal.screen(), "hit");

        assert_eq!(results.total, 2);
        assert_eq!(results.matches[0].start, (0, 4));
        assert_eq!(results.matches[1].start, (2, 4));

        let first = results.matches[0].locate(terminal.screen()).unwrap();
        assert_eq!(first, 1);
        assert_eq!(visible_range(results.matches[0], 0, 2, 8), Some(4..7));

        let last = results.matches[1].locate(terminal.screen()).unwrap();
        assert_eq!(last, 0);
        assert_eq!(visible_range(results.matches[1], 1, 2, 8), Some(12..15));
    }

    #[test]
    fn searches_across_soft_wrapped_rows() {
        let mut terminal = Terminal::new(TerminalConfig::new(4, 3));
        terminal.feed_str("abcdef");

        let found = find_default(terminal.screen(), "cde");

        assert_eq!(found.total, 1);
        assert_eq!(found.matches[0].start, (0, 2));
        assert_eq!(found.matches[0].end, (1, 0));
    }

    #[test]
    fn hard_line_breaks_stop_matches() {
        let mut terminal = Terminal::new(TerminalConfig::new(4, 3));
        terminal.feed_str("ab\r\ncd");

        assert_eq!(find_default(terminal.screen(), "bc").total, 0);
    }

    #[test]
    fn unicode_matches_include_wide_cells() {
        let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
        terminal.feed_str("A中B");

        let found = find_default(terminal.screen(), "中");

        assert_eq!(found.total, 1);
        assert_eq!(found.matches[0].start, (0, 1));
        assert_eq!(found.matches[0].end, (0, 2));
    }

    #[test]
    fn finds_overlapping_matches() {
        let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
        terminal.feed_str("aaaaa");

        assert_eq!(find_default(terminal.screen(), "aa").total, 4);
    }

    #[test]
    fn rejects_invalid_queries_and_alternate_screen() {
        let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
        terminal.feed_str("secret");

        assert!(!valid_query(""));
        assert!(!valid_query("a\nb"));
        assert!(!valid_query(&"a".repeat(MAX_QUERY_BYTES + 1)));

        terminal.feed_str("\x1b[?1049hsecret");

        assert_eq!(find_default(terminal.screen(), "secret").total, 0);
    }

    #[test]
    fn retains_recent_matches_with_bounded_memory() {
        let mut config = TerminalConfig::new(8, 2);
        config.scrollback_lines = MAX_MATCHES + 10;
        let mut terminal = Terminal::new(config);
        terminal.feed_str(&"x\r\n".repeat(MAX_MATCHES + 3));

        let results = find_default(terminal.screen(), "x");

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
    #[test]
    fn case_option_preserves_unicode_cell_coordinates() {
        let mut terminal = Terminal::new(TerminalConfig::new(40, 2));
        terminal.feed_str("Été ÉTÉ été");
        assert_eq!(find_default(terminal.screen(), "été").total, 1);

        let options = SearchOptions {
            case_sensitive: false,
            ..SearchOptions::default()
        };
        let found = find(terminal.screen(), "été", options);
        assert_eq!(found.total, 3);
        assert_eq!(found.matches[0].start, (0, 0));
        assert_eq!(found.matches[1].start, (0, 4));
        assert_eq!(found.matches[2].end, (0, 10));
    }

    #[test]
    fn lowercase_expansions_keep_the_original_cell() {
        let mut terminal = Terminal::new(TerminalConfig::new(20, 2));
        terminal.feed_str("İ Σ σ ς");
        let options = SearchOptions {
            case_sensitive: false,
            ..SearchOptions::default()
        };
        let expanded = find(terminal.screen(), "i\u{307}", options);
        assert_eq!(expanded.total, 1);
        assert_eq!(expanded.matches[0].start, (0, 0));
        assert_eq!(expanded.matches[0].end, (0, 0));
        assert_eq!(find(terminal.screen(), "σ", options).total, 3);
    }

    #[test]
    fn whole_words_exclude_letters_numbers_and_underscores() {
        let mut terminal = Terminal::new(TerminalConfig::new(60, 2));
        terminal.feed_str("cat scatter cat_ cat2 cat. _cat cat CAT");
        let words = SearchOptions {
            whole_word: true,
            ..SearchOptions::default()
        };
        assert_eq!(find(terminal.screen(), "cat", words).total, 3);
        let insensitive = SearchOptions {
            case_sensitive: false,
            ..words
        };
        assert_eq!(find(terminal.screen(), "cat", insensitive).total, 4);
    }

    #[test]
    fn whole_word_boundaries_follow_soft_wraps_and_hard_breaks() {
        let mut wrapped = Terminal::new(TerminalConfig::new(4, 4));
        wrapped.feed_str("xx cat catx");
        let options = SearchOptions {
            whole_word: true,
            ..SearchOptions::default()
        };
        let found = find(wrapped.screen(), "cat", options);
        assert_eq!(found.total, 1);
        assert_eq!(found.matches[0].start, (0, 3));
        assert_eq!(found.matches[0].end, (1, 1));
        let mut hard = Terminal::new(TerminalConfig::new(8, 3));
        hard.feed_str("cat\r\ncatx\r\ncat");
        assert_eq!(find(hard.screen(), "cat", options).total, 2);
    }

    #[test]
    fn word_boundaries_keep_combining_marks_and_wide_cells() {
        let mut terminal = Terminal::new(TerminalConfig::new(20, 2));
        terminal.feed_str("e\u{301} 中文 中");
        let options = SearchOptions {
            whole_word: true,
            ..SearchOptions::default()
        };
        assert_eq!(find(terminal.screen(), "e", options).total, 0);
        assert_eq!(find(terminal.screen(), "e\u{301}", options).total, 1);
        let wide = find(terminal.screen(), "中", options);
        assert_eq!(wide.total, 1);
        assert_eq!(wide.matches[0].end.1, wide.matches[0].start.1 + 1);
    }

    #[test]
    fn toggles_and_clear_invalidate_cached_matches() {
        let mut terminal = Terminal::new(TerminalConfig::new(15, 2));
        terminal.feed_str("A a");
        let mut state = SearchState::default();
        assert!(state.append("a"));
        let _ = state.navigate(terminal.screen(), SearchDirection::Older);
        assert_eq!(state.status(), "1/1");
        state.toggle(SearchOption::CaseSensitive);
        assert!(!state.options().case_sensitive);
        assert!(state.highlights(terminal.screen(), 0).is_empty());
        let _ = state.navigate(terminal.screen(), SearchDirection::Older);
        assert_eq!(state.status(), "2/2");
        state.toggle(SearchOption::WholeWord);
        assert!(state.options().whole_word);
        assert_eq!(state.status(), "Enter to search");
        assert!(state.clear_query());
        assert_eq!(state.status(), "Type to search");
        assert!(!state.clear_query());
    }

    #[test]
    fn visible_highlights_clip_and_prioritize_active_over_overlap() {
        let matches = [
            SearchMatch {
                start: (3, 0),
                end: (3, 1),
            },
            SearchMatch {
                start: (3, 1),
                end: (3, 2),
            },
            SearchMatch {
                start: (3, 2),
                end: (3, 3),
            },
            SearchMatch {
                start: (3, 3),
                end: (3, 4),
            },
        ];
        let highlights = visible_highlights(&matches, 1, 3, 1, 5);
        assert_eq!(highlights.len(), 3);
        let colors: Vec<Option<bool>> = (0..5)
            .map(|col| {
                let found: Vec<_> = highlights
                    .iter()
                    .filter(|hit| hit.selection.contains(CellPos::new(0, col)))
                    .collect();
                assert_eq!(found.len(), 1);
                found.first().map(|hit| hit.active)
            })
            .collect();
        assert_eq!(
            colors,
            [
                Some(false),
                Some(true),
                Some(true),
                Some(false),
                Some(false)
            ]
        );
        assert!(visible_highlights(&matches, 1, 4, 1, 5).is_empty());
        assert!(visible_highlights(&matches, 1, 0, 0, 0).is_empty());

        let spanning = SearchMatch {
            start: (2, 4),
            end: (4, 1),
        };
        assert_eq!(visible_range(spanning, 3, 1, 5), Some(0..5));
        assert_eq!(visible_range(spanning, 4, 1, 5), Some(0..2));
        assert_eq!(visible_range(spanning, 2, 1, 5), Some(4..5));
    }

    #[test]
    fn highlights_follow_manual_viewport_offsets_and_invalidation() {
        let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
        terminal.feed_str("old x\r\nmid\r\nnew x");
        let mut state = SearchState::default();
        assert!(state.append("x"));
        assert_eq!(
            state.navigate(terminal.screen(), SearchDirection::Older),
            Some(0)
        );
        let live = state.highlights(terminal.screen(), 0);
        assert_eq!(live.len(), 1);
        assert!(live[0].active);
        assert!(live[0].selection.contains(CellPos::new(1, 4)));
        let old = state.highlights(terminal.screen(), 1);
        assert_eq!(old.len(), 1);
        assert!(!old[0].active);
        assert!(old[0].selection.contains(CellPos::new(0, 4)));
        state.invalidate();
        assert!(state.highlights(terminal.screen(), 1).is_empty());
    }

    #[test]
    fn whole_word_search_retains_only_the_bounded_recent_results() {
        let mut config = TerminalConfig::new(8, 2);
        config.scrollback_lines = MAX_MATCHES + 10;
        let mut terminal = Terminal::new(config);
        terminal.feed_str(&"X\r\n".repeat(MAX_MATCHES + 3));
        let options = SearchOptions {
            whole_word: true,
            case_sensitive: false,
        };
        let results = find(terminal.screen(), "x", options);
        assert_eq!(results.total, MAX_MATCHES + 3);
        assert_eq!(results.matches.len(), MAX_MATCHES);
        assert_eq!(results.matches[0].start, (3, 0));
    }

    #[test]
    fn streaming_matcher_agrees_with_naive_ascii_word_search() {
        let alphabet = ['a', 'b', '_', ' '];
        let word = |character: char| character.is_alphanumeric() || character == '_';
        for length in 0..=6_usize {
            for mut encoded in 0..alphabet.len().pow(length as u32) {
                let text: Vec<char> = (0..length)
                    .map(|_| {
                        let character = alphabet[encoded % alphabet.len()];
                        encoded /= alphabet.len();
                        character
                    })
                    .collect();
                for query in ["a", "aa", "ab", "a_", "a b", "_", " "] {
                    let pattern: Vec<char> = query.chars().collect();
                    let options = SearchOptions {
                        whole_word: true,
                        ..SearchOptions::default()
                    };
                    let mut matcher = Matcher::new(query, options);
                    let mut actual: Vec<usize> = text
                        .iter()
                        .enumerate()
                        .filter_map(|(index, &character)| {
                            matcher
                                .push(character, (0, index), (0, index), word(character))
                                .map(|hit| hit.start.1)
                        })
                        .collect();
                    actual.extend(matcher.finish_line().map(|hit| hit.start.1));
                    let expected: Vec<usize> = text
                        .windows(pattern.len())
                        .enumerate()
                        .filter(|(index, window)| {
                            let end = *index + pattern.len();
                            *window == pattern.as_slice()
                                && (*index == 0 || !word(text[*index - 1]))
                                && (end == text.len() || !word(text[end]))
                        })
                        .map(|(index, _)| index)
                        .collect();
                    assert_eq!(actual, expected, "text={text:?}, query={query:?}");
                }
            }
        }
    }
}
