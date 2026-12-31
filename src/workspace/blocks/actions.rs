// SPDX-License-Identifier: GPL-3.0-or-later

//! Actionable command block menu model.

use super::block::Block;

/// Action available on one command block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockAction {
    /// Copy the sanitized command text.
    CopyCommand,
    /// Copy the sanitized output text.
    CopyOutput,
    /// Scroll the viewport to the block prompt.
    ScrollPrompt,
}

/// Returns available actions/labels for `block`, hiding empty text actions.
#[must_use]
pub fn block_actions(block: &Block) -> Vec<(BlockAction, &'static str)> {
    let mut items = Vec::new();
    if !block.command.is_empty() {
        items.push((BlockAction::CopyCommand, "Copy command"));
    }
    if !block.output.is_empty() {
        items.push((BlockAction::CopyOutput, "Copy output"));
    }
    items.push((BlockAction::ScrollPrompt, "Jump to prompt"));
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actionable_blocks_hide_empty_text_actions() {
        let block = Block {
            id: 1,
            command: String::new(),
            output: "out".into(),
            exit_code: Some(0),
            start_line: 1,
            end_line: 3,
        };
        let actions = block_actions(&block);
        assert_eq!(
            actions,
            vec![
                (BlockAction::CopyOutput, "Copy output"),
                (BlockAction::ScrollPrompt, "Jump to prompt"),
            ]
        );
        let empty = Block {
            output: String::new(),
            ..block
        };
        assert_eq!(
            block_actions(&empty),
            vec![(BlockAction::ScrollPrompt, "Jump to prompt")]
        );
    }
}
