// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility tab snapshot entry.

/// Tab entry in an [`A11ySnapshot`].
///
/// [`A11ySnapshot`]: super::A11ySnapshot
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct A11yTab {
    /// Visible tab title.
    pub title: String,
    /// Number of pane splits inside the tab.
    pub pane_count: usize,
    /// Whether the tab is active in the snapshot.
    pub active: bool,
}

impl A11yTab {
    /// Creates a tab entry.
    #[must_use]
    pub fn new(title: impl Into<String>, pane_count: usize, active: bool) -> Self {
        Self {
            title: title.into(),
            pane_count,
            active,
        }
    }

    /// Visible tab title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Number of pane splits inside the tab.
    #[must_use]
    pub const fn pane_count(&self) -> usize {
        self.pane_count
    }

    /// Whether the tab is active.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
    }
}
