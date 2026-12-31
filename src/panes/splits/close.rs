// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane removal and parent split collapsing.

use super::super::layout::{LayoutNode, PaneId, PaneLayout};

impl PaneLayout {
    /// Closes `pane` and collapses its now-empty parent split.
    ///
    /// Returns `Some(active)` after removing a pane, or `None` when `pane` is
    /// unknown or is the last remaining pane (the layout is never empty).
    /// Closing the active pane focuses the next pane in in-order wrap-around.
    pub fn close(&mut self, pane: PaneId) -> Option<PaneId> {
        let order: Vec<PaneId> = self.panes().collect();
        let index = order.iter().position(|id| *id == pane)?;
        if order.len() == 1 {
            return None;
        }
        let next = order.get((index + 1) % order.len()).copied()?;
        let root = std::mem::replace(&mut self.root, LayoutNode::Leaf(pane));
        self.root = remove_node(root, pane)?;
        if self.active == pane {
            self.active = next;
        }
        if self.zoom == Some(pane) {
            self.zoom = None;
        }
        Some(self.active)
    }
}

fn remove_node(node: LayoutNode, target: PaneId) -> Option<LayoutNode> {
    match node {
        LayoutNode::Leaf(id) => (id != target).then_some(LayoutNode::Leaf(id)),
        LayoutNode::Split {
            axis,
            ratio,
            first,
            second,
        } => match (remove_node(*first, target), remove_node(*second, target)) {
            (Some(first), Some(second)) => Some(LayoutNode::Split {
                axis,
                ratio,
                first: Box::new(first),
                second: Box::new(second),
            }),
            (first, second) => first.or(second),
        },
    }
}
