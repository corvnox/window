// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility tree queries and text dump entry point.

use super::dump::dump_node;
use super::node::AccessibilityNode;
use super::snapshot::A11ySnapshot;

/// Builds an accessibility tree from a [`A11ySnapshot`].
#[must_use]
pub fn build(snapshot: &A11ySnapshot) -> AccessibilityTree {
    AccessibilityTree::from_snapshot(snapshot)
}

/// Rooted accessibility tree with deterministic queries and text dump.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessibilityTree {
    root: AccessibilityNode,
}

impl AccessibilityTree {
    /// Wraps an existing root node.
    #[must_use]
    pub fn new(root: AccessibilityNode) -> Self {
        Self { root }
    }

    /// Returns the root node.
    #[must_use]
    pub const fn root(&self) -> &AccessibilityNode {
        &self.root
    }

    /// Consumes the tree and returns its root node.
    #[must_use]
    pub fn into_root(self) -> AccessibilityNode {
        self.root
    }

    /// Finds the first node with the given stable id in pre-order.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&AccessibilityNode> {
        self.root.find_node(id)
    }

    /// Returns the first focused node in pre-order.
    #[must_use]
    pub fn focused(&self) -> Option<&AccessibilityNode> {
        self.root.focused_node()
    }

    /// Number of nodes in the tree, including the root.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.root.count_nodes()
    }

    /// Renders a deterministic indented text dump for debugging and tests.
    ///
    /// Each line is `id role=<role> name=<quoted>` followed, when present, by
    /// `desc=<quoted>` and `bounds=(x,y,width,height)`, then
    /// `focused=<bool> selected=<bool>`. Children are indented by two spaces
    /// per depth level.
    #[must_use]
    pub fn to_text_dump(&self) -> String {
        let mut out = String::new();
        dump_node(&self.root, 0, &mut out);
        out
    }
}
