// SPDX-License-Identifier: GPL-3.0-or-later

//! Command block selection navigation.

use super::block::{Block, BlockSelection};
use super::history::BlockHistory;

impl BlockHistory {
    /// Moves selection according to `selection`, wrapping within bounds.
    pub fn select(&mut self, selection: BlockSelection) -> Option<&Block> {
        let len = self.blocks.len();
        if len == 0 {
            return None;
        }
        let current = self.selected_index().unwrap_or(len - 1);
        let next = match selection {
            BlockSelection::Newest => len - 1,
            BlockSelection::Previous => (current + len - 1) % len,
            BlockSelection::Next => (current + 1) % len,
        };
        self.selected = Some(next);
        self.blocks.get(next)
    }
}
