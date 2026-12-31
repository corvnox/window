// SPDX-License-Identifier: GPL-3.0-or-later

//! Conversions between live pane trees and serializable shapes.

use crate::panes::{LayoutNode, PaneId, PaneLayout};

use super::model::PaneShape;

pub(super) fn from_layout(layout: &PaneLayout, max_panes: usize) -> Option<PaneShape> {
    let mut next = 0usize;
    let shape = convert(layout.root(), &mut next, max_panes)?;
    (next > 0).then_some(shape)
}

pub(super) fn pane_count(shape: &PaneShape) -> usize {
    match shape {
        PaneShape::Leaf(_) => 1,
        PaneShape::Split { first, second, .. } => pane_count(first) + pane_count(second),
    }
}

pub(super) fn to_layout(shape: &PaneShape, panes: &[PaneId]) -> Option<PaneLayout> {
    if panes.is_empty() || pane_count(shape) != panes.len() {
        return None;
    }
    let mut index = 0usize;
    let root = rebuild(shape, panes, &mut index)?;
    PaneLayout::from_root(root, panes[0])
}

fn convert(node: &LayoutNode, next: &mut usize, max_panes: usize) -> Option<PaneShape> {
    match node {
        LayoutNode::Leaf(_) => {
            if *next >= max_panes {
                return None;
            }
            let ordinal = *next;
            *next += 1;
            Some(PaneShape::Leaf(ordinal))
        }
        LayoutNode::Split {
            axis,
            ratio,
            first,
            second,
        } => Some(PaneShape::Split {
            axis: (*axis).into(),
            ratio: if ratio.is_finite() {
                ratio.clamp(0.1, 0.9)
            } else {
                0.5
            },
            first: Box::new(convert(first, next, max_panes)?),
            second: Box::new(convert(second, next, max_panes)?),
        }),
    }
}

fn rebuild(shape: &PaneShape, panes: &[PaneId], index: &mut usize) -> Option<LayoutNode> {
    match shape {
        PaneShape::Leaf(ordinal) => {
            if *ordinal != *index {
                return None;
            }
            let pane = *panes.get(*index)?;
            *index += 1;
            Some(LayoutNode::Leaf(pane))
        }
        PaneShape::Split {
            axis,
            ratio,
            first,
            second,
        } => Some(LayoutNode::Split {
            axis: (*axis).into(),
            ratio: ratio.clamp(0.1, 0.9),
            first: Box::new(rebuild(first, panes, index)?),
            second: Box::new(rebuild(second, panes, index)?),
        }),
    }
}
