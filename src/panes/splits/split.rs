// SPDX-License-Identifier: GPL-3.0-or-later

//! Split insertion and ratio normalization.

use super::super::layout::{Axis, LayoutNode, PaneError, PaneId, PaneLayout};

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
