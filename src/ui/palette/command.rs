// SPDX-License-Identifier: GPL-3.0-or-later

//! Palette command entry model and query matching.

use crate::input::Action;

/// Maximum number of characters accepted in a palette query.
pub const MAX_QUERY_CHARS: usize = 64;

/// One selectable command palette entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    /// Action dispatched when the command is chosen.
    pub action: Action,
    /// Short English label shown in the palette.
    pub label: &'static str,
    /// CamelCase action name, searched alongside the label.
    pub name: &'static str,
    /// Default key binding for display, matching `input::shortcuts`.
    pub shortcut: &'static str,
    /// Short English description shown as a palette hint.
    pub description: &'static str,
}

impl Command {
    /// Whether `query` matches the label, action name or description.
    #[must_use]
    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        query.is_empty()
            || self.label.to_lowercase().contains(&query)
            || self.name.to_lowercase().contains(&query)
            || self.description.to_lowercase().contains(&query)
    }
}
