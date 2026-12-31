// SPDX-License-Identifier: GPL-3.0-or-later

//! Directional resize of the nearest matching split ancestor.

use super::super::layout::{Axis, LayoutNode, PaneError, PaneId, PaneLayout};
use super::split::normalize_ratio;

impl PaneLayout {
    /// Resizes the nearest ancestor split of `axis` containing `pane` by
    /// `delta` (positive moves right/down), clamping the ratio to `0.1..=0.9`.
    pub fn resize_along(&mut self, pane: PaneId, axis: Axis, delta: f32) -> Result<f32, PaneError> {
        let mut path = Vec::new();
        if !find_path(&self.root, pane, &mut path) {
            return Err(PaneError::PaneNotFound(pane));
        }
        if !delta.is_finite() {
            return Err(PaneError::InvalidRatio(delta));
        }
        for depth in (0..=path.len()).rev() {
            let node = node_at_mut(&mut self.root, &path[..depth])?;
            if let LayoutNode::Split {
                axis: current_axis,
                ratio,
                ..
            } = node
                && *current_axis == axis
            {
                let next = normalize_ratio(*ratio + delta)?;
                *ratio = next;
                return Ok(next);
            }
        }
        Err(PaneError::InvalidPath)
    }
}

fn find_path(node: &LayoutNode, target: PaneId, path: &mut Vec<bool>) -> bool {
    match node {
        LayoutNode::Leaf(id) => *id == target,
        LayoutNode::Split { first, second, .. } => {
            path.push(false);
            if find_path(first, target, path) {
                return true;
            }
            path.pop();
            path.push(true);
            if find_path(second, target, path) {
                return true;
            }
            path.pop();
            false
        }
    }
}

fn node_at_mut<'a>(
    root: &'a mut LayoutNode,
    path: &[bool],
) -> Result<&'a mut LayoutNode, PaneError> {
    let mut node = root;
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
    Ok(node)
}
