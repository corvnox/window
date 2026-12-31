// SPDX-License-Identifier: GPL-3.0-or-later

//! Recursive divider handle collection from the pane tree.

use crate::panes::{Axis, LayoutNode, PaneLayout, Rect};

use super::handle::DividerHandle;

/// Collects all split divider handles for `layout` within `width` x `height`.
#[must_use]
pub fn divider_handles(
    layout: &PaneLayout,
    width: u32,
    height: u32,
    hit_px: u32,
) -> Vec<DividerHandle> {
    let mut out = Vec::new();
    let root = Rect::new(0, 0, width, height);
    collect(
        layout.root(),
        root,
        &mut Vec::new(),
        hit_px.max(1),
        &mut out,
    );
    out
}

fn collect(
    node: &LayoutNode,
    rect: Rect,
    path: &mut Vec<bool>,
    hit_px: u32,
    out: &mut Vec<DividerHandle>,
) {
    let LayoutNode::Split {
        axis,
        ratio,
        first,
        second,
    } = node
    else {
        return;
    };
    let (a, b, boundary) = split(rect, *axis, *ratio);
    let (x, y, width, height) = match axis {
        Axis::Horizontal => (
            boundary.saturating_sub(hit_px / 2).max(rect.x),
            rect.y,
            hit_px.min(rect.width),
            rect.height,
        ),
        Axis::Vertical => (
            rect.x,
            boundary.saturating_sub(hit_px / 2).max(rect.y),
            rect.width,
            hit_px.min(rect.height),
        ),
    };
    out.push(DividerHandle {
        path: path.clone(),
        axis: *axis,
        container: rect,
        rect: Rect::new(x, y, width, height),
        ratio: *ratio,
    });
    path.push(false);
    collect(first, a, path, hit_px, out);
    path.pop();
    path.push(true);
    collect(second, b, path, hit_px, out);
    path.pop();
}

fn split(rect: Rect, axis: Axis, ratio: f32) -> (Rect, Rect, u32) {
    match axis {
        Axis::Horizontal => {
            let split = axis_extent(rect.width, ratio);
            let first = Rect::new(rect.x, rect.y, split, rect.height);
            let second = Rect::new(rect.x + split, rect.y, rect.width - split, rect.height);
            (first, second, rect.x + split)
        }
        Axis::Vertical => {
            let split = axis_extent(rect.height, ratio);
            let first = Rect::new(rect.x, rect.y, rect.width, split);
            let second = Rect::new(rect.x, rect.y + split, rect.width, rect.height - split);
            (first, second, rect.y + split)
        }
    }
}

fn axis_extent(extent: u32, ratio: f32) -> u32 {
    if extent == 0 {
        return 0;
    }
    let ideal = (f64::from(extent) * f64::from(ratio)).round() as u32;
    ideal.clamp(1.min(extent), extent.saturating_sub(1).max(1.min(extent)))
}
