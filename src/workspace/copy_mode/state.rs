// SPDX-License-Identifier: GPL-3.0-or-later

//! Copy-mode state construction, selection and exit.

use super::types::{CopyPoint, CopySelection};

/// Active keyboard copy-mode state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyMode {
    pub(super) active: bool,
    pub(super) cols: u16,
    pub(super) rows: u16,
    pub(super) cursor: CopyPoint,
    pub(super) anchor: Option<CopyPoint>,
}

impl Default for CopyMode {
    fn default() -> Self {
        Self {
            active: false,
            cols: 1,
            rows: 1,
            cursor: CopyPoint { row: 0, col: 0 },
            anchor: None,
        }
    }
}

impl CopyMode {
    /// Whether copy mode is active.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
    }

    /// Current cursor point.
    #[must_use]
    pub const fn cursor(&self) -> CopyPoint {
        self.cursor
    }

    /// Current selection if extending.
    #[must_use]
    pub fn selection(&self) -> Option<CopySelection> {
        self.anchor.map(|start| CopySelection {
            start,
            end: self.cursor,
        })
    }

    /// Enters copy mode at the top-left of a `cols` x `rows` grid.
    pub fn enter(&mut self, cols: u16, rows: u16) {
        self.active = true;
        self.cols = cols.max(1);
        self.rows = rows.max(1);
        self.cursor = CopyPoint { row: 0, col: 0 };
        self.anchor = None;
    }

    /// Exits copy mode and clears selection.
    pub fn exit(&mut self) {
        self.active = false;
        self.anchor = None;
    }
}
