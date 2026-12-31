// SPDX-License-Identifier: GPL-3.0-or-later

//! Copy-mode key handling.

use super::state::CopyMode;
use super::types::{CopyKey, CopyOutcome, CopyPoint, CopySelection};

impl CopyMode {
    /// Handles one key, moving within bounds, extending, copying or exiting.
    pub fn handle(&mut self, key: CopyKey, page: u16) -> CopyOutcome {
        if !self.active {
            return CopyOutcome::Handled;
        }
        let page = page.max(1);
        let max_col = self.cols - 1;
        let max_row = self.rows - 1;
        match key {
            CopyKey::CharLeft => self.cursor.col = self.cursor.col.saturating_sub(1),
            CopyKey::CharRight => self.cursor.col = (self.cursor.col + 1).min(max_col),
            CopyKey::LineUp => self.cursor.row = self.cursor.row.saturating_sub(1),
            CopyKey::LineDown => self.cursor.row = (self.cursor.row + 1).min(max_row),
            CopyKey::PageUp => self.cursor.row = self.cursor.row.saturating_sub(page),
            CopyKey::PageDown => {
                self.cursor.row = self.cursor.row.saturating_add(page).min(max_row)
            }
            CopyKey::LineStart => self.cursor.col = 0,
            CopyKey::LineEnd => self.cursor.col = max_col,
            CopyKey::Top => self.cursor = CopyPoint { row: 0, col: 0 },
            CopyKey::Bottom => {
                self.cursor = CopyPoint {
                    row: max_row,
                    col: max_col,
                }
            }
            CopyKey::ToggleExtend => {
                self.anchor = if self.anchor.is_some() {
                    None
                } else {
                    Some(self.cursor)
                };
            }
            CopyKey::Copy => {
                let selection = self.selection().unwrap_or(CopySelection {
                    start: self.cursor,
                    end: self.cursor,
                });
                self.exit();
                return CopyOutcome::Copy(selection);
            }
            CopyKey::Exit => {
                self.exit();
                return CopyOutcome::Exit;
            }
        }
        CopyOutcome::Handled
    }
}
