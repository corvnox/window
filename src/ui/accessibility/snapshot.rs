// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility snapshot input data.

use super::rect::A11yRect;
use super::tab::A11yTab;

/// Input required to build an [`AccessibilityTree`].
///
/// Owned data keeps the tree independent from the running app state. Use
/// [`A11ySnapshot::new`] and the `with_*` builders for optional focus and
/// geometry.
///
/// [`AccessibilityTree`]: super::AccessibilityTree
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct A11ySnapshot {
    /// Window title announced for the root node.
    pub window_title: String,
    /// Tabs in strip order.
    pub tabs: Vec<A11yTab>,
    /// Text of the status line; may be empty.
    pub status_text: String,
    /// Focused pane index inside the active tab (clamped to its pane count).
    pub active_pane: usize,
    /// Window bounds in pixels, when known.
    pub window_bounds: Option<A11yRect>,
    /// Tab strip bounds in pixels, when known.
    pub tab_list_bounds: Option<A11yRect>,
    /// Active tab-panel content bounds in pixels, when known.
    pub content_bounds: Option<A11yRect>,
    /// Bounds for the active tab's panes in pane order.
    pub pane_bounds: Vec<A11yRect>,
    /// Additional host control labels exposed as buttons.
    pub controls: Vec<String>,
    /// Current IME composition status, when composing.
    pub ime_status: Option<String>,
    /// Latest notification center summary.
    pub notifications: Option<String>,
}

impl A11ySnapshot {
    /// Creates a snapshot with no optional geometry and focus on pane 0.
    #[must_use]
    pub fn new(
        window_title: impl Into<String>,
        tabs: Vec<A11yTab>,
        status_text: impl Into<String>,
    ) -> Self {
        Self {
            window_title: window_title.into(),
            tabs,
            status_text: status_text.into(),
            ..Self::default()
        }
    }
}
