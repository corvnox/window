// SPDX-License-Identifier: GPL-3.0-or-later

//! Selection drag state and range queries.

use corvnox_types::CellPos;

/// Mouse drag selection with inclusive row-major endpoints.
///
/// [`Selection::begin`] starts a drag, [`Selection::update`] moves the focus
/// while dragging, and [`Selection::finish`] commits the range while keeping
/// it queryable. [`Selection::clear`] drops the range entirely.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub(super) anchor: Option<CellPos>,
    pub(super) focus: Option<CellPos>,
    pub(super) active: bool,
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
}
