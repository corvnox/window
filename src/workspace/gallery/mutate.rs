// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery preview selection mutations.

use super::model::{Gallery, GalleryEntry};

impl Gallery {
    /// Positions the preview selection within bounds.
    pub fn set_index(&mut self, index: usize) {
        if !self.entries.is_empty() {
            self.index = index.min(self.entries.len() - 1);
        }
    }

    /// Advances preview selection and returns it.
    pub fn next_entry(&mut self) -> Option<&GalleryEntry> {
        if self.entries.is_empty() {
            return None;
        }
        self.index = (self.index + 1) % self.entries.len();
        self.entries.get(self.index)
    }
}
