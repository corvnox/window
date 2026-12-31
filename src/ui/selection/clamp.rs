// SPDX-License-Identifier: GPL-3.0-or-later

//! Grid clamping and wide-glyph expansion.

use corvnox_types::CellPos;

use super::source::SelectionSource;
use super::state::Selection;

impl Selection {
    /// Clamps the range to a `cols` x `rows` grid; an empty grid clears.
    ///
    /// Columns past the right edge clamp to the last column. An endpoint past
    /// the bottom edge clamps to the grid's bottom-right cell, matching the
    /// clipping used by [`Selection::text`]; a range entirely below the grid is
    /// cleared.
    pub fn clamp(&mut self, cols: usize, rows: usize) {
        if cols == 0 || rows == 0 {
            self.clear();
            return;
        }
        let (Some(anchor), Some(focus)) = (self.anchor, self.focus) else {
            return;
        };
        let last_col = cols - 1;
        let last_row = rows - 1;
        if anchor.row.min(focus.row) > last_row {
            self.clear();
            return;
        }
        let clamp = |pos: CellPos| {
            if pos.row > last_row {
                CellPos::new(last_row, last_col)
            } else {
                CellPos::new(pos.row, pos.col.min(last_col))
            }
        };
        self.anchor = Some(clamp(anchor));
        self.focus = Some(clamp(focus));
    }

    /// Expands endpoints to cover both cells of any selected wide glyph.
    #[must_use]
    pub fn expanded<S: SelectionSource + ?Sized>(&self, source: &S) -> Self {
        let mut result = *self;
        let size = source.size();
        result.clamp(size.cols, size.rows);
        if let Some((mut start, mut end)) = result.normalized() {
            while start.col > 0 && source.is_continuation(start) {
                start.col -= 1;
            }
            while end.col + 1 < size.cols
                && source.is_continuation(CellPos::new(end.row, end.col + 1))
            {
                end.col += 1;
            }
            result.anchor = Some(start);
            result.focus = Some(end);
        }
        result
    }
}
