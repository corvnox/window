// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure mouse selection state for terminal panes.
//!
//! [`Selection`] stores drag endpoints in cell coordinates. Endpoints stay
//! independent of OS events and of `corvnox-kernel`; text extraction goes
//! through [`SelectionSource`], which [`super::ScreenSource`] adapts to the
//! active kernel screen; [`super::paint_selection`] draws the highlight.
//! Selection ranges are inclusive and ordered row-major: rows between the
//! endpoints are fully covered, while the first/last rows use the endpoint
//! columns.

use corvnox_types::{CellPos, CellSize};

/// Read-only cell grid used by [`Selection::text`].
///
/// Implementations should mirror the active screen. Blank cells return `None`
/// from [`SelectionSource::cell_text`] (becoming spaces during extraction);
/// continuation cells of wide graphemes are skipped via
/// [`SelectionSource::is_continuation`].
pub trait SelectionSource {
    /// Grid dimensions in cells.
    fn size(&self) -> CellSize;

    /// Leading text at `pos`, or `None` for a blank or out-of-bounds cell.
    fn cell_text(&self, pos: CellPos) -> Option<&str>;

    /// Whether the row continues on the next visual row (soft wrap).
    fn row_wrapped(&self, row: usize) -> bool {
        let _ = row;
        false
    }

    /// Whether `pos` is the trailing continuation cell of a wide glyph.
    fn is_continuation(&self, pos: CellPos) -> bool {
        let _ = pos;
        false
    }
}

/// Mouse drag selection with inclusive row-major endpoints.
///
/// [`Selection::begin`] starts a drag, [`Selection::update`] moves the focus
/// while dragging, and [`Selection::finish`] commits the range while keeping
/// it queryable. [`Selection::clear`] drops the range entirely.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    anchor: Option<CellPos>,
    focus: Option<CellPos>,
    active: bool,
}

impl Selection {
    /// Creates an empty, inactive selection.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            anchor: None,
            focus: None,
            active: false,
        }
    }

    /// Starts a new drag at `pos`, replacing any previous range.
    pub fn begin(&mut self, pos: CellPos) {
        self.anchor = Some(pos);
        self.focus = Some(pos);
        self.active = true;
    }

    /// Moves the drag focus to `pos`; ignored unless a drag is active.
    pub fn update(&mut self, pos: CellPos) {
        if self.active && self.anchor.is_some() {
            self.focus = Some(pos);
        }
    }

    /// Ends the drag, keeping the selected range for queries and copying.
    pub fn finish(&mut self) {
        self.active = false;
    }

    /// Clears the endpoints and ends any drag.
    pub fn clear(&mut self) {
        self.anchor = None;
        self.focus = None;
        self.active = false;
    }

    /// Returns `true` while a mouse drag is in progress.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
    }

    /// Returns inclusive endpoints in row-major order, or `None` if empty.
    ///
    /// A range committed with [`Selection::finish`] still returns endpoints;
    /// only [`Selection::clear`] (or an empty selection) returns `None`.
    #[must_use]
    pub fn normalized(&self) -> Option<(CellPos, CellPos)> {
        let (anchor, focus) = (self.anchor?, self.focus?);
        if (anchor.row, anchor.col) <= (focus.row, focus.col) {
            Some((anchor, focus))
        } else {
            Some((focus, anchor))
        }
    }

    /// Returns `true` when `pos` lies in the inclusive row-major range.
    #[must_use]
    pub fn contains(&self, pos: CellPos) -> bool {
        let Some((start, end)) = self.normalized() else {
            return false;
        };
        let key = (pos.row, pos.col);
        key >= (start.row, start.col) && key <= (end.row, end.col)
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    struct MockSource {
        size: CellSize,
        cells: Vec<Vec<Option<String>>>,
        continuations: Vec<CellPos>,
    }

    impl MockSource {
        fn rows(rows: &[&str]) -> Self {
            let cols = rows
                .iter()
                .map(|row| row.chars().count())
                .max()
                .unwrap_or(0);
            let cells = rows
                .iter()
                .map(|row| {
                    let mut line: Vec<Option<String>> = row
                        .chars()
                        .map(|ch| (ch != ' ').then(|| ch.to_string()))
                        .collect();
                    line.resize(cols, None);
                    line
                })
                .collect();
            Self {
                size: CellSize::new(rows.len(), cols),
                cells,
                continuations: Vec::new(),
            }
        }
    }

    impl SelectionSource for MockSource {
        fn size(&self) -> CellSize {
            self.size
        }

        fn cell_text(&self, pos: CellPos) -> Option<&str> {
            self.cells.get(pos.row)?.get(pos.col)?.as_deref()
        }

        fn is_continuation(&self, pos: CellPos) -> bool {
            self.continuations.contains(&pos)
        }
    }

    #[test]
    fn drag_forward_and_backward_extracts_in_row_major_order() {
        let source = MockSource::rows(&["hello", "world", "tail"]);
        let mut forward = Selection::new();
        forward.begin(CellPos::new(0, 2));
        assert!(forward.is_active());
        forward.update(CellPos::new(2, 1));
        forward.finish();
        assert!(!forward.is_active());
        assert_eq!(
            forward.normalized(),
            Some((CellPos::new(0, 2), CellPos::new(2, 1)))
        );
        assert_eq!(forward.text(&source).as_deref(), Some("llo\nworld\nta"));

        let mut backward = Selection::new();
        backward.begin(CellPos::new(2, 1));
        backward.update(CellPos::new(0, 2));
        backward.finish();
        assert_eq!(backward.normalized(), forward.normalized());
        assert_eq!(backward.text(&source), forward.text(&source));
    }

    #[test]
    fn contains_matches_inclusive_row_major_range() {
        let mut selection = Selection::new();
        selection.begin(CellPos::new(0, 2));
        selection.update(CellPos::new(2, 1));
        assert!(selection.contains(CellPos::new(0, 2)));
        assert!(selection.contains(CellPos::new(0, 4)));
        assert!(selection.contains(CellPos::new(1, 0)));
        assert!(selection.contains(CellPos::new(1, 4)));
        assert!(selection.contains(CellPos::new(2, 1)));
        assert!(!selection.contains(CellPos::new(0, 1)));
        assert!(!selection.contains(CellPos::new(2, 2)));
        assert!(!Selection::new().contains(CellPos::new(0, 0)));
    }

    #[test]
    fn single_cell_and_clear() {
        let source = MockSource::rows(&["abc", "def"]);
        let mut selection = Selection::new();
        selection.begin(CellPos::new(0, 1));
        selection.finish();
        assert_eq!(
            selection.normalized(),
            Some((CellPos::new(0, 1), CellPos::new(0, 1)))
        );
        assert_eq!(selection.text(&source).as_deref(), Some("b"));
        selection.update(CellPos::new(1, 1));
        assert_eq!(selection.normalized().unwrap().0, CellPos::new(0, 1));
        selection.clear();
        assert!(!selection.is_active());
        assert_eq!(selection.normalized(), None);
        assert_eq!(selection.text(&source), None);
    }

    #[test]
    fn extraction_trims_blanks_keeps_blank_rows_and_skips_continuations() {
        let source = MockSource::rows(&["ab   ", "     ", "c    "]);
        let mut selection = Selection::new();
        selection.begin(CellPos::new(0, 0));
        selection.update(CellPos::new(2, 4));
        assert_eq!(selection.text(&source).as_deref(), Some("ab\n\nc"));

        let wide = MockSource {
            size: CellSize::new(1, 4),
            cells: vec![vec![
                Some("a".to_owned()),
                Some("界".to_owned()),
                None,
                Some("b".to_owned()),
            ]],
            continuations: vec![CellPos::new(0, 2)],
        };
        let mut selection = Selection::new();
        selection.begin(CellPos::new(0, 0));
        selection.update(CellPos::new(0, 3));
        assert_eq!(selection.text(&wide).as_deref(), Some("a界b"));
        // Beginning on a continuation must include the complete wide glyph.
        selection.begin(CellPos::new(0, 2));
        selection.update(CellPos::new(0, 3));
        assert_eq!(selection.text(&wide).as_deref(), Some("界b"));
    }

    #[test]
    fn clamp_and_text_clip_to_grid_bounds() {
        let source = MockSource::rows(&["hello", "world"]);
        let mut selection = Selection::new();
        selection.begin(CellPos::new(0, 2));
        selection.update(CellPos::new(8, 1));
        assert_eq!(selection.text(&source).as_deref(), Some("llo\nworld"));
        selection.begin(CellPos::new(8, 1));
        selection.update(CellPos::new(0, 2));
        assert_eq!(selection.text(&source).as_deref(), Some("llo\nworld"));
        selection.begin(CellPos::new(1, 2));
        selection.update(CellPos::new(8, 1));
        assert_eq!(selection.text(&source).as_deref(), Some("rld"));
        selection.clamp(5, 2);
        assert_eq!(
            selection.normalized(),
            Some((CellPos::new(1, 2), CellPos::new(1, 4)))
        );
        assert_eq!(selection.text(&source).as_deref(), Some("rld"));
        selection.begin(CellPos::new(9, 9));
        selection.update(CellPos::new(20, 20));
        assert_eq!(selection.text(&source), None);
        selection.clamp(0, 2);
        assert_eq!(selection.normalized(), None);
    }
}
