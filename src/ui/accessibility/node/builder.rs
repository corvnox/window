// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility node builders.

use super::super::rect::A11yRect;
use super::model::AccessibilityNode;

impl AccessibilityNode {
    /// Sets the description text.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Sets the node bounds.
    #[must_use]
    pub const fn with_bounds(mut self, bounds: A11yRect) -> Self {
        self.bounds = Some(bounds);
        self
    }

    /// Sets or clears the node bounds.
    #[must_use]
    pub const fn with_optional_bounds(mut self, bounds: Option<A11yRect>) -> Self {
        self.bounds = bounds;
        self
    }

    /// Sets the focused flag.
    #[must_use]
    pub const fn with_focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Sets the selected flag.
    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Appends one child node.
    #[must_use]
    pub fn with_child(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }

    /// Appends child nodes in iteration order.
    #[must_use]
    pub fn with_children(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        self.children.extend(children);
        self
    }
}
