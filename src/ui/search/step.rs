// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-character KMP matching step.

use super::SearchMatch;
use super::matcher::{Matcher, Seen};
use super::result::Point;

impl Matcher {
    pub(super) fn push(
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
