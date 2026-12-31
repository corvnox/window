// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded per-pane command block history.

use std::collections::VecDeque;

use super::block::Block;

/// Bounded block history for one pane.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockHistory {
    pub(super) blocks: VecDeque<Block>,
    pub(super) max_blocks: usize,
    pub(super) next_id: u64,
    pub(super) selected: Option<usize>,
    pub(super) prompt_end_line: Option<usize>,
    pub(super) command_start_line: Option<usize>,
}

impl BlockHistory {
    /// Creates a bounded history retaining at most `max_blocks` blocks.
    #[must_use]
    pub fn new(max_blocks: usize) -> Self {
        Self {
            max_blocks: max_blocks.max(1),
            ..Self::default()
        }
    }

    /// Number of retained blocks.
    #[must_use]
    pub fn len(&self) -> usize {
        self.blocks.len()
    }

    /// Whether no blocks are retained.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// Retained blocks in chronological order.
    #[must_use]
    pub fn blocks(&self) -> &VecDeque<Block> {
        &self.blocks
    }

    /// Currently selected index, defaulting to newest when present.
    #[must_use]
    pub fn selected_index(&self) -> Option<usize> {
        if self.blocks.is_empty() {
            return None;
        }
        Some(
            self.selected
                .unwrap_or(self.blocks.len() - 1)
                .min(self.blocks.len() - 1),
        )
    }

    /// Selected block, if any.
    #[must_use]
    pub fn selected(&self) -> Option<&Block> {
        self.selected_index()
            .and_then(|index| self.blocks.get(index))
    }

    pub(super) fn push(&mut self, mut block: Block) {
        block.id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.blocks.push_back(block);
        while self.blocks.len() > self.max_blocks {
            self.blocks.pop_front();
        }
        self.selected = Some(self.blocks.len() - 1);
    }

    /// Clears all blocks and pending marks.
    pub fn clear(&mut self) {
        self.blocks.clear();
        self.selected = None;
        self.prompt_end_line = None;
        self.command_start_line = None;
    }
}
