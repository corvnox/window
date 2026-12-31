// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane layout container and stable in-order traversal.

use super::types::{LayoutNode, PaneId};

/// Binary split-pane layout with active focus and zoom state.
#[derive(Clone, Debug, PartialEq)]
pub struct PaneLayout {
    pub(crate) root: LayoutNode,
    pub(crate) active: PaneId,
    pub(crate) zoom: Option<PaneId>,
}
impl PaneLayout {
    /// Creates a layout holding one pane.
    #[must_use]
    pub fn new(pane: PaneId) -> Self {
        Self {
            root: LayoutNode::Leaf(pane),
            active: pane,
            zoom: None,
        }
    }
    /// Builds a layout from an existing tree when `active` is present.
    #[must_use]
    pub fn from_root(root: LayoutNode, active: PaneId) -> Option<Self> {
        let layout = Self {
            root,
            active,
            zoom: None,
        };
        layout.contains(active).then_some(layout)
    }
    /// Returns the root of the layout tree.
    #[must_use]
    pub const fn root(&self) -> &LayoutNode {
        &self.root
    }
    /// Iterates panes in stable in-order (left/top before right/bottom).
    pub fn panes(&self) -> impl Iterator<Item = PaneId> + '_ {
        let mut out = Vec::new();
        collect_panes(&self.root, &mut out);
        out.into_iter()
    }
    /// Whether `pane` is present in the layout.
    #[must_use]
    pub fn contains(&self, pane: PaneId) -> bool {
        self.panes().any(|id| id == pane)
    }
}
fn collect_panes(node: &LayoutNode, out: &mut Vec<PaneId>) {
    match node {
        LayoutNode::Leaf(pane) => out.push(*pane),
        LayoutNode::Split { first, second, .. } => {
            collect_panes(first, out);
            collect_panes(second, out);
        }
    }
}
