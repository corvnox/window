// SPDX-License-Identifier: GPL-3.0-or-later

//! Inline tab rename input model.

use super::meta::sanitize_tab_title;

/// Active rename buffer for the selected tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenameInput {
    active: bool,
    buffer: String,
    max_chars: usize,
}

impl RenameInput {
    /// Creates an inactive rename buffer.
    #[must_use]
    pub fn new(max_chars: usize) -> Self {
        Self {
            active: false,
            buffer: String::new(),
            max_chars: max_chars.max(1),
        }
    }

    /// Whether rename input is currently capturing keys.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
    }

    /// Current sanitized rename buffer.
    #[must_use]
    pub fn buffer(&self) -> &str {
        &self.buffer
    }

    /// Starts renaming with `current` title, replacing it on first typed char?
    /// The buffer keeps the current title for editing.
    pub fn start(&mut self, current: &str) {
        self.active = true;
        self.buffer = sanitize_tab_title(current, self.max_chars);
    }

    /// Inserts a printable character, ignoring controls and overflow.
    pub fn insert(&mut self, ch: char) -> bool {
        if !self.active || ch.is_control() || self.buffer.chars().count() >= self.max_chars {
            return false;
        }
        self.buffer.push(ch);
        true
    }

    /// Removes the last character.
    pub fn backspace(&mut self) -> bool {
        if self.active && self.buffer.pop().is_some() {
            self.buffer.shrink_to_fit();
            true
        } else {
            false
        }
    }

    /// Commits a non-empty sanitized title and closes input.
    pub fn commit(&mut self) -> Option<String> {
        if !self.active {
            return None;
        }
        let title = sanitize_tab_title(&self.buffer, self.max_chars);
        self.close();
        (!title.is_empty()).then_some(title)
    }

    /// Cancels rename input.
    pub fn cancel(&mut self) {
        self.close();
    }

    fn close(&mut self) {
        self.active = false;
        self.buffer.clear();
    }
}
