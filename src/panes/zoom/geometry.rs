// SPDX-License-Identifier: GPL-3.0-or-later

//! Recursive pane rectangle computation with minimum extents.

use super::super::layout::{Axis, LayoutNode, PaneId, PaneLayout};
use super::rect::{MIN_PANE_HEIGHT, MIN_PANE_WIDTH, Rect};

impl PaneLayout {
    /// Computes pixel rectangles for all panes (1-pixel minimum extents).
    pub fn rects(&self, width: u32, height: u32) -> Vec<(PaneId, Rect)> {
        self.rects_with_minimums(width, height, MIN_PANE_WIDTH, MIN_PANE_HEIGHT)
    }
    /// Computes pixel rectangles honoring minimum pane extents.
    ///
    /// Children never overlap and their areas sum to the parent area. When a
    /// container cannot give both children the minimum, it splits evenly.
    pub fn rects_with_minimums(
        &self,
        width: u32,
        height: u32,
        min_width: u32,
        min_height: u32,
    ) -> Vec<(PaneId, Rect)> {
        let mut out = Vec::new();
        let root = Rect::new(0, 0, width, height);
        collect_rects(&self.root, root, min_width, min_height, &mut out);
        out
    }
}

fn collect_rects(
    node: &LayoutNode,
    rect: Rect,
    min_width: u32,
    min_height: u32,
    out: &mut Vec<(PaneId, Rect)>,
) {
    match node {
        LayoutNode::Leaf(pane) => out.push((*pane, rect)),
        LayoutNode::Split {
            axis,
            ratio,
            first,
            second,
        } => {
            let (a, b) = split_rect(rect, *axis, *ratio, min_width, min_height);
            collect_rects(first, a, min_width, min_height, out);
            collect_rects(second, b, min_width, min_height, out);
        }
    }
}

fn split_rect(rect: Rect, axis: Axis, ratio: f32, min_width: u32, min_height: u32) -> (Rect, Rect) {
    let horizontal = axis == Axis::Horizontal;
    let (extent, min) = if horizontal {
        (rect.width, min_width)
    } else {
        (rect.height, min_height)
    };
    let split = split_extent(extent, ratio, min);
    if horizontal {
        let x = rect.x.saturating_add(split);
        let first = Rect::new(rect.x, rect.y, split, rect.height);
        let second = Rect::new(x, rect.y, rect.width - split, rect.height);
        (first, second)
    } else {
        let y = rect.y.saturating_add(split);
        let first = Rect::new(rect.x, rect.y, rect.width, split);
        let second = Rect::new(rect.x, y, rect.width, rect.height - split);
        (first, second)
    }
}

fn split_extent(extent: u32, ratio: f32, min: u32) -> u32 {
    if extent == 0 {
        return 0;
    }
    let half = extent / 2;
    let min = min.min(half);
    let max = extent - min;
    let ideal = f64::from(extent) * f64::from(ratio);
    let ideal = if ideal.is_finite() {
        ideal.round() as u32
    } else {
        half
    };
    ideal.clamp(min, max)
}
