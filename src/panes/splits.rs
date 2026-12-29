// SPDX-License-Identifier: GPL-3.0-or-later

//! Split, close and resize operations on the pane tree.

use super::layout::{Axis, LayoutNode, PaneError, PaneId, PaneLayout};

/// Smallest accepted share of the first split child.
pub const MIN_SPLIT_RATIO: f32 = 0.1;
/// Largest accepted share of the first split child.
pub const MAX_SPLIT_RATIO: f32 = 0.9;

/// Clamps finite ratios into `0.1..=0.9`, rejecting non-finite values.
pub fn normalize_ratio(ratio: f32) -> Result<f32, PaneError> {
    if !ratio.is_finite() {
        return Err(PaneError::InvalidRatio(ratio));
    }
    Ok(ratio.clamp(MIN_SPLIT_RATIO, MAX_SPLIT_RATIO))
}

impl PaneLayout {
    /// Splits `active` into first (existing pane) and second (`new_pane`).
    ///
    /// The existing pane stays active; focus moves with [`Self::set_active`].
    /// Splitting clears any zoom state. Ratios are clamped to `0.1..=0.9`.
    pub fn split(
        &mut self,
        active: PaneId,
        new_pane: PaneId,
        axis: Axis,
        ratio: f32,
    ) -> Result<(), PaneError> {
        if !self.contains(active) {
            return Err(PaneError::PaneNotFound(active));
        }
        if self.contains(new_pane) {
            return Err(PaneError::DuplicatePane(new_pane));
        }
        let ratio = normalize_ratio(ratio)?;
        if !split_leaf(&mut self.root, active, new_pane, axis, ratio) {
            return Err(PaneError::PaneNotFound(active));
        }
        self.zoom = None;
        Ok(())
    }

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

    /// Sets the first-child ratio of the split selected by `path`.
    ///
    /// Path entries walk from the root: `false` selects `first`, `true`
    /// selects `second`; an empty path targets the root split itself.
    pub fn resize(&mut self, path: &[bool], ratio: f32) -> Result<(), PaneError> {
        let ratio = normalize_ratio(ratio)?;
        let mut node = &mut self.root;
        for &right in path {
            node = match node {
                LayoutNode::Split { first, second, .. } => {
                    if right {
                        second
                    } else {
                        first
                    }
                }
                LayoutNode::Leaf(_) => return Err(PaneError::InvalidPath),
            };
        }
        match node {
            LayoutNode::Split { ratio: current, .. } => {
                *current = ratio;
                Ok(())
            }
            LayoutNode::Leaf(_) => Err(PaneError::InvalidPath),
        }
    }
}

fn split_leaf(
    node: &mut LayoutNode,
    target: PaneId,
    new_pane: PaneId,
    axis: Axis,
    ratio: f32,
) -> bool {
    match node {
        LayoutNode::Leaf(id) if *id == target => {
            *node = LayoutNode::Split {
                axis,
                ratio,
                first: Box::new(LayoutNode::Leaf(target)),
                second: Box::new(LayoutNode::Leaf(new_pane)),
            };
            true
        }
        LayoutNode::Leaf(_) => false,
        LayoutNode::Split { first, second, .. } => {
            split_leaf(first, target, new_pane, axis, ratio)
                || split_leaf(second, target, new_pane, axis, ratio)
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_builds_nested_tree_and_validates() {
        let (a, b, c) = (PaneId::new(1), PaneId::new(2), PaneId::new(3));
        let mut layout = PaneLayout::new(a);
        layout.split(a, b, Axis::Horizontal, 0.5).expect("split");
        layout.split(a, c, Axis::Vertical, 5.0).expect("split");
        assert_eq!(layout.active(), a);
        assert_eq!(layout.panes().collect::<Vec<_>>(), vec![a, c, b]);
        let duplicate = layout.split(a, b, Axis::Horizontal, 0.5);
        assert_eq!(duplicate, Err(PaneError::DuplicatePane(b)));
        let missing = layout.split(PaneId::new(9), PaneId::new(4), Axis::Horizontal, 0.5);
        assert_eq!(missing, Err(PaneError::PaneNotFound(PaneId::new(9))));
        let mut invalid = PaneLayout::new(a);
        let nan = invalid.split(a, b, Axis::Horizontal, f32::NAN);
        assert!(matches!(nan, Err(PaneError::InvalidRatio(value)) if value.is_nan()));
        assert_eq!(invalid.panes().collect::<Vec<_>>(), vec![a]);
        assert_eq!(normalize_ratio(0.0), Ok(MIN_SPLIT_RATIO));
        assert_eq!(normalize_ratio(1.0), Ok(MAX_SPLIT_RATIO));
    }

    #[test]
    fn close_collapses_parent_and_keeps_last_pane() {
        let (a, b, c) = (PaneId::new(1), PaneId::new(2), PaneId::new(3));
        let mut layout = PaneLayout::new(a);
        layout.split(a, b, Axis::Horizontal, 0.5).expect("split");
        layout.split(a, c, Axis::Vertical, 0.5).expect("split");
        assert_eq!(layout.close(c), Some(a));
        assert_eq!(
            layout.root(),
            &LayoutNode::Split {
                axis: Axis::Horizontal,
                ratio: 0.5,
                first: Box::new(LayoutNode::Leaf(a)),
                second: Box::new(LayoutNode::Leaf(b)),
            }
        );
        layout.set_active(a).expect("active");
        assert_eq!(layout.close(a), Some(b));
        assert_eq!(layout.active(), b);
        assert_eq!(layout.root(), &LayoutNode::Leaf(b));
        assert_eq!(layout.close(b), None);
        assert_eq!(layout.close(PaneId::new(9)), None);
        assert_eq!(layout.panes().collect::<Vec<_>>(), vec![b]);
    }
}
