// SPDX-License-Identifier: GPL-3.0-or-later

//! Palette filtering and wrap navigation.

use crate::input::Action;

use super::catalog::COMMANDS;
use super::command::{Command, MAX_QUERY_CHARS};
use super::state::PaletteState;

impl PaletteState {
    /// Moves the selection to the next match, wrapping to the first.
    pub fn move_next(&mut self) {
        let len = self.filtered().len().max(1);
        self.selected = (self.selected_index() + 1) % len;
    }

    /// Moves the selection to the previous match, wrapping to the last.
    pub fn move_previous(&mut self) {
        let len = self.filtered().len().max(1);
        self.selected = (self.selected_index() + len - 1) % len;
    }

    /// Selected row clamped to the filtered results, or zero when empty.
    #[must_use]
    pub fn selected_index(&self) -> usize {
        self.selected.min(self.filtered().len().saturating_sub(1))
    }

    /// Commands matching the current query, in catalog order.
    #[must_use]
    pub fn filtered(&self) -> Vec<Command> {
        COMMANDS
            .iter()
            .copied()
            .filter(|c| self.matches(c))
            .collect()
    }

    /// Whether `command` matches the current (bounded) query.
    #[must_use]
    pub fn matches(&self, command: &Command) -> bool {
        command.matches(self.effective_query())
    }

    /// Command at the clamped selection, or `None` when nothing matches.
    #[must_use]
    pub fn selected_command(&self) -> Option<Command> {
        self.filtered().get(self.selected_index()).copied()
    }

    /// Action of the selected command, or `None` when nothing matches.
    #[must_use]
    pub fn selected_action(&self) -> Option<Action> {
        self.selected_command().map(|command| command.action)
    }

    fn effective_query(&self) -> &str {
        match self.query.char_indices().nth(MAX_QUERY_CHARS) {
            Some((end, _)) => &self.query[..end],
            None => &self.query,
        }
    }
}
