// SPDX-License-Identifier: GPL-3.0-or-later

//! [`SelectionSource`] adapter over the kernel screen view.

use corvnox_kernel::{Cell, CellWidth};
use corvnox_types::{CellPos, CellSize};

use super::super::selection::SelectionSource;
use super::view::ScreenSource;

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
