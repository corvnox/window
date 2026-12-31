// SPDX-License-Identifier: GPL-3.0-or-later

//! Command block navigation, copy and prompt jump actions.

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::workspace::blocks::{Block, BlockSelection};

impl AppState {
    fn active_block_history_mut(&mut self) -> Option<&mut crate::workspace::blocks::BlockHistory> {
        let key = {
            let tab = self.active_tab();
            (tab.id, tab.layout.active())
        };
        let max_blocks = self.config.blocks.max_blocks;
        let table = &mut self.workspace.blocks;
        table
            .entry(key)
            .or_insert_with(|| crate::workspace::blocks::BlockHistory::new(max_blocks));
        table.get_mut(&key)
    }

    fn selected_block(&mut self) -> Option<Block> {
        if !self.config.blocks.enabled {
            return None;
        }
        self.active_block_history_mut()?.selected().cloned()
    }

    pub(super) fn ws_select_block(&mut self, forward: bool) {
        if !self.config.blocks.enabled {
            return;
        }
        let selection = if forward {
            BlockSelection::Next
        } else {
            BlockSelection::Previous
        };
        if let Some(history) = self.active_block_history_mut() {
            let _ = history.select(selection);
        }
        self.dirty = true;
    }

    pub(super) fn ws_copy_block(&mut self, command: bool) -> Result<(), WindowError> {
        let Some(block) = self.selected_block() else {
            self.ws_notify("no command block selected");
            return Ok(());
        };
        let (text, label) = if command {
            (block.command, "block command")
        } else {
            (block.output, "block output")
        };
        if text.is_empty() {
            self.ws_notify("selected block text is empty");
            return Ok(());
        }
        self.ws_copy_text(&text, label);
        Ok(())
    }

    pub(super) fn ws_jump_block_prompt(&mut self) -> Result<(), WindowError> {
        let Some(block) = self.selected_block() else {
            return Ok(());
        };
        self.jump_to_absolute_line(block.start_line)?;
        Ok(())
    }

    pub(super) fn jump_to_absolute_line(&mut self, line: usize) -> Result<(), WindowError> {
        let (rows, limit) = {
            let tab = self.active_tab();
            let screen = tab.active_session()?.pane().screen();
            (screen.size().rows, screen.scrollback_len())
        };
        let desired_top = line.saturating_sub(rows / 2);
        let offset = limit.saturating_sub(desired_top).min(limit);
        let tab = self.active_tab_mut();
        let pane = tab.layout.active();
        tab.set_scroll_offset(pane, offset);
        tab.wheel_remainders.remove(&pane);
        tab.mark_dirty(pane);
        self.dirty = true;
        self.touch_activity();
        Ok(())
    }
}
