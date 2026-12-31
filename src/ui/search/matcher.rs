// SPDX-License-Identifier: GPL-3.0-or-later

//! Streaming KMP matcher state.

use std::collections::VecDeque;

use super::kmp::failure_table;
use super::query::search_chars;
use super::result::Point;
use super::{SearchMatch, SearchOptions};

#[derive(Clone, Copy)]
pub(super) struct Seen {
    pub(super) start: Point,
    pub(super) before_word: bool,
}

pub(super) struct Matcher {
    pub(super) pattern: Vec<char>,
    pub(super) failure: Vec<usize>,
    pub(super) matched: usize,
    pub(super) positions: VecDeque<Seen>,
    pub(super) whole_word: bool,
    pub(super) previous_word: bool,
    pub(super) pending: Option<SearchMatch>,
}

impl Matcher {
    pub(super) fn new(query: &str, options: SearchOptions) -> Self {
        let pattern: Vec<char> = query
            .chars()
            .flat_map(|character| search_chars(character, options.case_sensitive))
            .collect();
        let failure = failure_table(&pattern);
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
    pub(super) fn finish_line(&mut self) -> Option<SearchMatch> {
        self.matched = 0;
        self.positions.clear();
        self.previous_word = false;
        self.pending.take()
    }
}
