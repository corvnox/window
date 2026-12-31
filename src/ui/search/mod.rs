// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded streaming search across terminal scrollback.

mod editing;
mod find;
mod highlight;
mod kmp;
mod matcher;
mod navigation;
mod query;
mod record;
mod result;
mod state;
mod step;
#[cfg(test)]
mod tests;

pub(crate) use highlight::SearchHighlight;
pub(crate) use query::{MAX_QUERY_BYTES, SearchOption, SearchOptions, valid_query};
pub(crate) use result::{SearchMatch, SearchResults};
pub(crate) use state::{SearchDirection, SearchState};
