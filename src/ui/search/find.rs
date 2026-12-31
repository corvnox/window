// SPDX-License-Identifier: GPL-3.0-or-later

//! Screen scanning for search matches.

use corvnox_kernel::{CellWidth, Screen};
use corvnox_types::CellPos;

use crate::ui::{ScreenSource, SelectionSource};

use super::matcher::Matcher;
use super::query::search_chars;
use super::record::Recorder;
use super::{SearchOptions, SearchResults, valid_query};

#[cfg(test)]
pub(super) fn find(screen: &Screen, query: &str, options: SearchOptions) -> SearchResults {
    find_with_limit(screen, query, options, super::record::MAX_MATCHES)
}

pub(super) fn find_with_limit(
    screen: &Screen,
    query: &str,
    options: SearchOptions,
    max_matches: usize,
) -> SearchResults {
    if !valid_query(query) || screen.alt_active() {
        return SearchResults::default();
    }

    let size = screen.size();
    let limit = screen.scrollback_len();
    let mut matcher = Matcher::new(query, options);
    let mut recorder = Recorder::new(max_matches);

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
                recorder.record(matcher.push(
                    character,
                    (absolute, col),
                    (absolute, end_col),
                    word,
                ));
            }
        }

        if !source.row_wrapped(row) {
            recorder.record(matcher.finish_line());
        }
    }
    recorder.record(matcher.finish_line());

    recorder.into_results()
}
