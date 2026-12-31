// SPDX-License-Identifier: GPL-3.0-or-later

//! Borrowed kernel screen view with scrollback offset.

use corvnox_kernel::{Cell, Screen};
use corvnox_types::CellPos;

/// Borrowed kernel screen view used to extract selected text.
#[derive(Clone, Copy)]
pub struct ScreenSource<'a> {
    pub(super) screen: &'a Screen,
    pub(super) offset: usize,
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

    pub(super) fn history_row(&self, row: usize) -> Option<usize> {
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
