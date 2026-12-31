// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility node accessors.

use super::super::rect::A11yRect;
use super::super::role::Role;
use super::model::AccessibilityNode;

impl AccessibilityNode {
    /// Stable node identifier.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Semantic role.
    #[must_use]
    pub const fn role(&self) -> Role {
        self.role
    }

    /// Accessible name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Description text.
    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Bounds in window pixels, when known.
    #[must_use]
    pub const fn bounds(&self) -> Option<A11yRect> {
        self.bounds
    }

    /// Whether the node holds keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Whether the node is selected.
    #[must_use]
    pub const fn is_selected(&self) -> bool {
        self.selected
    }

    /// Child nodes in presentation order.
    #[must_use]
    pub fn children(&self) -> &[Self] {
        &self.children
    }
}
