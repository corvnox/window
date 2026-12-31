// SPDX-License-Identifier: GPL-3.0-or-later

//! Command block types and text bounds.

/// Maximum preserved command characters per block.
pub(super) const MAX_COMMAND_CHARS: usize = 4096;
/// Maximum preserved output characters per block.
pub(super) const MAX_OUTPUT_CHARS: usize = 16_384;

/// One completed command block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// Stable block index (increasing within one pane).
    pub id: u64,
    /// Sanitized command text between prompt end and command start.
    pub command: String,
    /// Sanitized output text between command start and command end.
    pub output: String,
    /// Exit status reported by OSC 133 `D` when present.
    pub exit_code: Option<i32>,
    /// Absolute screen line where the block started.
    pub start_line: usize,
    /// Absolute screen line where the block ended.
    pub end_line: usize,
}

/// Selected block navigation direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockSelection {
    /// Newest block.
    Newest,
    /// Older block than the current selection.
    Previous,
    /// Newer block than the current selection.
    Next,
}
