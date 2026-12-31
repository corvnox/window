// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC 133 shell mark observation for command blocks.

use corvnox_kernel::ShellMarkKind;

use super::block::{Block, MAX_COMMAND_CHARS, MAX_OUTPUT_CHARS};
use super::history::BlockHistory;
use super::sanitize::sanitize_block_text;

impl BlockHistory {
    /// Observes one OSC 133 mark at `line`; returns true when a block changed.
    pub fn observe<F>(
        &mut self,
        kind: ShellMarkKind,
        exit_code: Option<i32>,
        line: usize,
        capture: F,
    ) -> bool
    where
        F: Fn(usize, usize) -> String,
    {
        match kind {
            ShellMarkKind::PromptStart => false,
            ShellMarkKind::PromptEnd => {
                self.prompt_end_line = Some(line);
                self.command_start_line = None;
                false
            }
            ShellMarkKind::CommandStart => {
                self.command_start_line = Some(line);
                false
            }
            ShellMarkKind::CommandEnd => {
                let Some(prompt_end) = self.prompt_end_line else {
                    return false;
                };
                let command_start = self.command_start_line.unwrap_or(prompt_end);
                let command = capture(prompt_end, command_start);
                let output = capture(command_start, line);
                self.push(Block {
                    id: 0,
                    command: sanitize_block_text(&command, MAX_COMMAND_CHARS),
                    output: sanitize_block_text(&output, MAX_OUTPUT_CHARS),
                    exit_code,
                    start_line: prompt_end,
                    end_line: line,
                });
                self.prompt_end_line = None;
                self.command_start_line = None;
                true
            }
        }
    }
}
