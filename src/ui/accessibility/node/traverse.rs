// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility node tree traversal helpers.

use super::model::AccessibilityNode;

impl AccessibilityNode {
    pub(crate) fn find_node(&self, id: &str) -> Option<&Self> {
        if self.id == id {
            return Some(self);
        }
        self.children.iter().find_map(|child| child.find_node(id))
    }

    pub(crate) fn focused_node(&self) -> Option<&Self> {
        if self.focused {
            return Some(self);
        }
        self.children.iter().find_map(Self::focused_node)
    }

    pub(crate) fn count_nodes(&self) -> usize {
        1 + self.children.iter().map(Self::count_nodes).sum::<usize>()
    }
}
