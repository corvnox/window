// SPDX-License-Identifier: GPL-3.0-or-later

//! Adapts a `corvnox-kernel` [`Screen`] to [`SelectionSource`].

use corvnox_kernel::{Cell, CellWidth, Screen};
use corvnox_types::{CellPos, CellSize};

use super::selection::SelectionSource;

/// Borrowed kernel screen view used to extract selected text.
#[derive(Clone, Copy)]
pub struct ScreenSource<'a> {
    screen: &'a Screen,
    offset: usize,
}

impl<'a> ScreenSource<'a> {
    /// Wraps a kernel screen for selection queries.
    #[must_use]
    pub const fn new(screen: &'a Screen) -> Self {
        Self { screen, offset: 0 }
    }

    /// Wraps the same visible rows as the renderer, including scrollback.
    #[must_use]
    pub fn with_offset(screen: &'a Screen, offset: usize) -> Self {
        let offset = if screen.alt_active() {
            0
        } else {
            offset.min(screen.scrollback_len())
        };
        Self { screen, offset }
    }

    fn history_row(&self, row: usize) -> Option<usize> {
        (row < self.offset).then(|| self.screen.scrollback_len() - self.offset + row)
    }

    pub(crate) fn cell(&self, pos: CellPos) -> Option<&Cell> {
        let size = self.screen.size();
        if pos.row >= size.rows || pos.col >= size.cols {
            return None;
        }
        if let Some(row) = self.history_row(pos.row) {
            self.screen.scrollback_cell(row, pos.col)
        } else {
            self.screen
                .cell(CellPos::new(pos.row - self.offset, pos.col))
        }
    }

    /// Returns the underlying kernel screen.
    #[must_use]
    pub const fn screen(self) -> &'a Screen {
        self.screen
    }
}

impl SelectionSource for ScreenSource<'_> {
    fn size(&self) -> CellSize {
        self.screen.size()
    }

    fn cell_text(&self, pos: CellPos) -> Option<&str> {
        let size = self.screen.size();
        if pos.row >= size.rows || pos.col >= size.cols {
            return None;
        }
        if let Some(row) = self.history_row(pos.row) {
            self.screen.scrollback_text_at(row, pos.col)
        } else {
            self.screen
                .text_at(CellPos::new(pos.row - self.offset, pos.col))
        }
    }

    fn row_wrapped(&self, row: usize) -> bool {
        if row >= self.screen.size().rows {
            return false;
        }
        if let Some(row) = self.history_row(row) {
            self.screen.scrollback_row_wrapped(row)
        } else {
            self.screen.row_wrapped(row - self.offset)
        }
    }

    fn is_continuation(&self, pos: CellPos) -> bool {
        matches!(
            self.cell(pos).map(Cell::width),
            Some(CellWidth::Continuation)
        )
    }
}

#[cfg(test)]
mod tests {
    use corvnox_kernel::{Terminal, TerminalConfig};

    use super::*;
    use crate::ui::Selection;

    fn terminal(cols: usize, rows: usize, text: &str) -> Terminal {
        let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
        terminal.feed_str(text);
        terminal
    }

    #[test]
    fn exposes_screen_size_and_cell_text() {
        let terminal = terminal(8, 2, "hello\r\nworld");
        let source = ScreenSource::new(terminal.screen());
        assert_eq!(source.screen().size(), source.size());
        assert_eq!(source.size(), CellSize::new(2, 8));
        assert_eq!(source.cell_text(CellPos::new(0, 0)), Some("h"));
        assert_eq!(source.cell_text(CellPos::new(1, 4)), Some("d"));
        assert_eq!(source.cell_text(CellPos::new(0, 7)), None);
        assert_eq!(source.cell_text(CellPos::new(2, 0)), None);
        assert!(!source.is_continuation(CellPos::new(0, 0)));
    }

    #[test]
    fn extracts_selection_across_rows_and_wide_glyphs() {
        let wide = terminal(4, 1, "a界b");
        let source = ScreenSource::new(wide.screen());
        assert_eq!(source.cell_text(CellPos::new(0, 0)), Some("a"));
        assert_eq!(source.cell_text(CellPos::new(0, 1)), Some("界"));
        assert_eq!(source.cell_text(CellPos::new(0, 2)), None);
        assert!(source.is_continuation(CellPos::new(0, 2)));
        assert_eq!(source.cell_text(CellPos::new(0, 3)), Some("b"));

        let mut selection = Selection::new();
        selection.begin(CellPos::new(0, 0));
        selection.update(CellPos::new(0, 3));
        selection.finish();
        assert_eq!(selection.text(&source).as_deref(), Some("a界b"));

        let rows = terminal(8, 2, "hello\r\nworld");
        let source = ScreenSource::new(rows.screen());
        let mut selection = Selection::new();
        selection.begin(CellPos::new(0, 3));
        selection.update(CellPos::new(1, 2));
        selection.finish();
        assert_eq!(selection.text(&source).as_deref(), Some("lo\nwor"));
    }

    #[test]
    fn history_and_live_rows_share_renderer_coordinates() {
        let terminal = terminal(8, 2, "first\r\nsecond\r\nthird");
        let source = ScreenSource::with_offset(terminal.screen(), 1);
        assert_eq!(source.cell_text(CellPos::new(0, 0)), Some("f"));
        assert_eq!(source.cell_text(CellPos::new(1, 0)), Some("s"));
        assert_eq!(source.cell_text(CellPos::new(2, 0)), None);
        let mut selected = Selection::new();
        selected.begin(CellPos::new(0, 0));
        selected.update(CellPos::new(1, 5));
        selected.finish();
        assert_eq!(selected.text(&source).as_deref(), Some("first\nsecond"));
    }

    #[test]
    fn copy_joins_soft_wraps_and_expands_wide_endpoints() {
        let wrapped = terminal(4, 3, "abcdef");
        let source = ScreenSource::new(wrapped.screen());
        let mut selected = Selection::new();
        selected.begin(CellPos::new(0, 2));
        selected.update(CellPos::new(1, 1));
        selected.finish();
        assert_eq!(selected.text(&source).as_deref(), Some("cdef"));

        let wide = terminal(4, 1, "a界b");
        let source = ScreenSource::new(wide.screen());
        selected.begin(CellPos::new(0, 2));
        selected.finish();
        assert_eq!(selected.text(&source).as_deref(), Some("界"));
        assert_eq!(
            selected.expanded(&source).normalized(),
            Some((CellPos::new(0, 1), CellPos::new(0, 2)))
        );
    }

    #[test]
    fn alternate_screen_never_exposes_primary_history() {
        let mut terminal = terminal(8, 2, "first\r\nsecond\r\nthird");
        terminal.feed_str("\x1b[?1049hALT");
        let source = ScreenSource::with_offset(terminal.screen(), usize::MAX);
        assert_eq!(source.cell_text(CellPos::new(0, 0)), Some("A"));
    }
}
