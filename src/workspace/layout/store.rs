// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded named saved layouts.

use std::collections::VecDeque;

use super::shape::PaneShape;

/// Maximum saved layout name characters.
pub const MAX_LAYOUT_NAME_CHARS: usize = 64;

/// Sanitizes a layout name; returns `None` when nothing printable remains.
#[must_use]
pub fn sanitize_layout_name(raw: &str) -> Option<String> {
    let name: String = raw
        .chars()
        .filter(|ch| !ch.is_control() && !matches!(ch, '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FEFF}'))
        .take(MAX_LAYOUT_NAME_CHARS)
        .collect();
    let trimmed = name.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// Bounded named layout store with cycling selection.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayoutStore {
    entries: VecDeque<(String, PaneShape)>,
    max_entries: usize,
    cursor: usize,
}

impl LayoutStore {
    /// Creates a store retaining at most `max_entries` layouts.
    #[must_use]
    pub fn new(max_entries: usize) -> Self {
        Self {
            max_entries: max_entries.max(1),
            ..Self::default()
        }
    }

    /// Number of stored layouts.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the store is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Stores or replaces a named shape, evicting the oldest when full.
    pub fn save(&mut self, name: &str, mut shape: PaneShape) -> bool {
        let Some(name) = sanitize_layout_name(name) else {
            return false;
        };
        if shape.pane_count() > 64 || !shape.sanitize(64) {
            return false;
        }
        if let Some(index) = self.entries.iter().position(|(key, _)| key == &name) {
            self.entries.remove(index);
        }
        while self.entries.len() >= self.max_entries {
            self.entries.pop_front();
        }
        self.entries.push_back((name, shape));
        self.cursor = self.entries.len().saturating_sub(1);
        true
    }

    /// Looks up a layout by sanitized name.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&PaneShape> {
        let name = sanitize_layout_name(name)?;
        self.entries
            .iter()
            .find(|(key, _)| key == &name)
            .map(|(_, shape)| shape)
    }

    /// Advances the cursor and returns the next saved layout.
    pub fn next_layout(&mut self) -> Option<&PaneShape> {
        if self.entries.is_empty() {
            return None;
        }
        self.cursor = (self.cursor + 1) % self.entries.len();
        self.entries.get(self.cursor).map(|(_, shape)| shape)
    }

    /// Saved layout names in order.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.entries.iter().map(|(name, _)| name.as_str()).collect()
    }
}
