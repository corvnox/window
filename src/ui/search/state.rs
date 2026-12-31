// SPDX-License-Identifier: GPL-3.0-or-later

//! Search direction and state container.

use super::{SearchOptions, SearchResults};

#[derive(Clone, Copy)]
pub(crate) enum SearchDirection {
    Older,
    Newer,
}

pub(crate) struct SearchState {
    pub(super) query: String,
    pub(super) options: SearchOptions,
    pub(super) results: Option<SearchResults>,
    pub(super) current: usize,
    pub(super) max_matches: usize,
}

impl Default for SearchState {
    fn default() -> Self {
        Self {
            query: String::new(),
            options: SearchOptions::default(),
            results: None,
            current: 0,
            max_matches: super::record::MAX_MATCHES,
        }
    }
}
