// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded recent match recorder.

use std::collections::VecDeque;

use super::{SearchMatch, SearchResults};

pub(super) const MAX_MATCHES: usize = 2048;

pub(super) struct Recorder {
    recent: VecDeque<SearchMatch>,
    total: usize,
    previous: Option<SearchMatch>,
    max_matches: usize,
}

impl Recorder {
    pub(super) fn new(max_matches: usize) -> Self {
        Self {
            recent: VecDeque::new(),
            total: 0,
            previous: None,
            max_matches: max_matches.max(1),
        }
    }

    pub(super) fn record(&mut self, hit: Option<SearchMatch>) {
        if let Some(hit) = hit
            && self.previous != Some(hit)
        {
            if self.recent.len() >= self.max_matches {
                self.recent.pop_front();
            }

            self.recent.push_back(hit);
            self.previous = Some(hit);
            self.total = self.total.saturating_add(1);
        }
    }

    pub(super) fn into_results(self) -> SearchResults {
        SearchResults {
            matches: self.recent.into_iter().collect(),
            total: self.total,
        }
    }
}
