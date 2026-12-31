// SPDX-License-Identifier: GPL-3.0-or-later

//! Visible search highlight selection ranges.

use std::ops::Range;

use corvnox_types::CellPos;

use super::super::Selection;
use super::result::SearchMatch;

/// A clipped, disjoint range of visible cells to paint. Active matches take
/// precedence, so overlapping matches never repaint the same cell twice.
pub(crate) struct SearchHighlight {
    pub(crate) selection: Selection,
    pub(crate) active: bool,
}

pub(super) fn visible_range(
    hit: SearchMatch,
    top: usize,
    rows: usize,
    cols: usize,
) -> Option<Range<usize>> {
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

pub(super) fn visible_highlights(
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
