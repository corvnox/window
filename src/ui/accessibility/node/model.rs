// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility tree node model.

use super::super::rect::A11yRect;
use super::super::role::Role;

/// One node of the accessibility tree.
///
/// IDs are deterministic structural names such as `window`, `tab-list`,
/// `tab-0`, `tab-panel`, `tab-0-pane-0` and `status`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessibilityNode {
    /// Stable node identifier.
    pub id: String,
    /// Semantic role.
    pub role: Role,
    /// Accessible name announced by assistive technology.
    pub name: String,
    /// Longer description or state summary; may be empty.
    pub description: String,
    /// Bounds in window pixels, when known.
    pub bounds: Option<A11yRect>,
    /// Whether the node currently holds keyboard focus.
    pub focused: bool,
    /// Whether the node is the selected tab or panel.
    pub selected: bool,
    /// Child nodes in deterministic presentation order.
    pub children: Vec<AccessibilityNode>,
}

impl AccessibilityNode {
    /// Creates an empty leaf node.
    #[must_use]
    pub fn new(id: impl Into<String>, role: Role, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            role,
            name: name.into(),
            description: String::new(),
            bounds: None,
            focused: false,
            selected: false,
            children: Vec::new(),
        }
    }
}
