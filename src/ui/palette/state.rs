// SPDX-License-Identifier: GPL-3.0-or-later

//! Palette visibility, query and selection state.

use super::command::MAX_QUERY_CHARS;

/// Command palette visibility, query text and selected row.
///
/// Opening and closing reset the query and selection; input is routed only
/// while [`PaletteState::is_open`] is true.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaletteState {
    /// Whether the palette is visible.
    pub open: bool,
    /// Current query text, capped at [`MAX_QUERY_CHARS`] by `insert_char`.
    pub query: String,
    /// Selected row within the filtered list; clamped when read.
    pub selected: usize,
}

impl PaletteState {
    /// Creates a closed palette with an empty query and selection at zero.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the palette with a fresh query and the first row selected.
    pub fn open(&mut self) {
        self.open = true;
        self.query.clear();
        self.selected = 0;
    }

    /// Closes the palette and discards the query and selection.
    pub fn close(&mut self) {
        self.open = false;
        self.query.clear();
        self.selected = 0;
    }

    /// Toggles visibility, resetting the query and selection either way.
    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.query.clear();
        self.selected = 0;
    }

    /// Whether the palette is currently visible.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Appends `ch` (ignoring control characters), caps the query at
    /// [`MAX_QUERY_CHARS`] characters and selects the first match.
    pub fn insert_char(&mut self, ch: char) {
        if ch.is_control() || self.query.chars().count() >= MAX_QUERY_CHARS {
            return;
        }
        self.query.push(ch);
        self.selected = 0;
    }

    /// Removes the last query character and selects the first match.
    pub fn backspace(&mut self) {
        if self.query.pop().is_some() {
            self.selected = 0;
        }
    }

    /// Clears the query and selects the first row of the full catalog.
    pub fn clear_query(&mut self) {
        self.query.clear();
        self.selected = 0;
    }
}
