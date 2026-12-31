// SPDX-License-Identifier: GPL-3.0-or-later

//! Search query validation, options and character case expansion.

pub(crate) const MAX_QUERY_BYTES: usize = 256;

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
pub(super) fn search_chars(character: char, case_sensitive: bool) -> impl Iterator<Item = char> {
    let lowercase = (!case_sensitive).then(|| {
        // Greek final sigma has the same case-insensitive meaning as sigma.
        (if character == 'ς' { 'σ' } else { character }).to_lowercase()
    });
    case_sensitive
        .then_some(character)
        .into_iter()
        .chain(lowercase.into_iter().flatten())
}
