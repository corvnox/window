// SPDX-License-Identifier: GPL-3.0-or-later

//! Selected text extraction.

use corvnox_types::CellPos;

use super::source::SelectionSource;
use super::state::Selection;

impl Selection {
    /// Extracts selected text from `source`.
    ///
    /// Hard line breaks become `\n`; soft wraps are joined. Blank cells become
    /// spaces, wide-glyph continuation cells are skipped, and trailing blanks
    /// are trimmed per row. The range is clipped to the source grid (including selections that
    /// extend past the bottom); `None` means no selected cells are in bounds.
    #[must_use]
    pub fn text<S: SelectionSource + ?Sized>(&self, source: &S) -> Option<String> {
        let (start, end) = self.expanded(source).normalized()?;
        let size = source.size();
        if size.cols == 0 || size.rows == 0 {
            return None;
        }
        let max_row = size.rows - 1;
        let max_col = size.cols - 1;
        if start.row > max_row {
            return None;
        }
        let start = CellPos::new(start.row, start.col.min(max_col));
        let end = if end.row > max_row {
            CellPos::new(max_row, max_col)
        } else {
            CellPos::new(end.row, end.col.min(max_col))
        };
        let mut output = String::new();
        for row in start.row..=end.row {
            if row > start.row && !source.row_wrapped(row - 1) {
                output.push('\n');
            }
            let first_col = if row == start.row { start.col } else { 0 };
            let last_col = if row == end.row { end.col } else { max_col };
            let mut line = String::new();
            let mut content_end = 0;
            for col in first_col..=last_col {
                let pos = CellPos::new(row, col);
                if source.is_continuation(pos) {
                    continue;
                }
                match source.cell_text(pos) {
                    Some(text) => {
                        line.push_str(text);
                        content_end = line.len();
                    }
                    None => line.push(' '),
                }
            }
            if row < end.row && source.row_wrapped(row) {
                output.push_str(&line[..content_end]);
            } else {
                output.push_str(line.trim_end());
            }
        }
        Some(output)
    }
}
