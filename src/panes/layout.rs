// SPDX-License-Identifier: GPL-3.0-or-later

//! Core pane identifiers, tree nodes, errors and traversal.

use std::fmt;

/// Stable identifier of a pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PaneId(u64);
impl PaneId {
    /// Creates an id from its raw value.
    #[must_use]
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }
    /// Returns the raw id value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}
impl fmt::Display for PaneId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "pane {}", self.0)
    }
}
/// Axis along which a split divides its container.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    /// First child on the left, second on the right; divides width.
    Horizontal,
    /// First child above, second below; divides height.
    Vertical,
}
/// Binary split-pane tree node.
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutNode {
    /// A single pane.
    Leaf(PaneId),
    /// A split of two children; `ratio` is the first child's share.
    Split {
        /// Split direction.
        axis: Axis,
        /// First child share, normalized to `0.1..=0.9`.
        ratio: f32,
        /// First child (left or top).
        first: Box<LayoutNode>,
        /// Second child (right or bottom).
        second: Box<LayoutNode>,
    },
}
/// Error returned by pane tree operations.
#[derive(Clone, Debug, PartialEq)]
pub enum PaneError {
    /// Referenced pane is not in the layout.
    PaneNotFound(PaneId),
    /// Pane id is already present in the layout.
    DuplicatePane(PaneId),
    /// Ratio was non-finite or otherwise invalid.
    InvalidRatio(f32),
    /// Split path did not identify a split node.
    InvalidPath,
}
impl fmt::Display for PaneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PaneNotFound(pane) => write!(f, "{pane} not found"),
            Self::DuplicatePane(pane) => write!(f, "{pane} already exists"),
            Self::InvalidRatio(value) => write!(f, "invalid split ratio {value}"),
            Self::InvalidPath => write!(f, "invalid split path"),
        }
    }
}
impl std::error::Error for PaneError {}
/// Binary split-pane layout with active focus and zoom state.
#[derive(Clone, Debug, PartialEq)]
pub struct PaneLayout {
    pub(super) root: LayoutNode,
    pub(super) active: PaneId,
    pub(super) zoom: Option<PaneId>,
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
#[cfg(test)]
mod tests {
    use super::*;
    use crate::panes::Rect;
    #[test]
    fn new_layout_and_in_order_panes() {
        let (a, b, c) = (PaneId::new(1), PaneId::new(2), PaneId::new(3));
        let layout = PaneLayout::new(a);
        assert!(layout.contains(a));
        assert!(!layout.contains(b));
        assert_eq!(layout.root(), &LayoutNode::Leaf(a));
        assert_eq!(layout.panes().collect::<Vec<_>>(), vec![a]);
        assert_eq!(a.get(), 1);
        assert_eq!(a.to_string(), "pane 1");
        let mut layout = PaneLayout::new(a);
        layout.split(a, b, Axis::Horizontal, 0.5).expect("split");
        layout.split(a, c, Axis::Vertical, 0.5).expect("split");
        assert_eq!(layout.panes().collect::<Vec<_>>(), vec![a, c, b]);
    }
    #[test]
    fn resize_walks_split_path() {
        let (a, b, c) = (PaneId::new(1), PaneId::new(2), PaneId::new(3));
        let mut layout = PaneLayout::new(a);
        layout.split(a, b, Axis::Horizontal, 0.5).expect("split");
        layout.split(a, c, Axis::Vertical, 0.5).expect("split");
        assert_eq!(layout.resize(&[], 0.3), Ok(()));
        assert_eq!(layout.resize(&[false], 0.8), Ok(()));
        assert_eq!(layout.resize(&[true], 0.5), Err(PaneError::InvalidPath));
        assert_eq!(
            layout.resize(&[false, false], 0.5),
            Err(PaneError::InvalidPath)
        );
        assert_eq!(
            layout.resize(&[], f32::INFINITY),
            Err(PaneError::InvalidRatio(f32::INFINITY))
        );
        match layout.root() {
            LayoutNode::Split { ratio, first, .. } => {
                assert_eq!(*ratio, 0.3);
                assert!(matches!(
                    first.as_ref(),
                    LayoutNode::Split { ratio, .. } if *ratio == 0.8
                ));
            }
            other => panic!("expected split, got {other:?}"),
        }
    }
    fn assert_rect(entry: (PaneId, Rect), pane: PaneId, x: u32, y: u32, w: u32, h: u32) {
        assert_eq!(
            (entry.0, entry.1.x, entry.1.y, entry.1.width, entry.1.height),
            (pane, x, y, w, h)
        );
    }
    #[test]
    fn rects_nested_math_and_minimums() {
        let (a, b, c) = (PaneId::new(1), PaneId::new(2), PaneId::new(3));
        let mut layout = PaneLayout::new(a);
        layout.split(a, b, Axis::Horizontal, 0.5).expect("split");
        layout.split(a, c, Axis::Vertical, 0.5).expect("split");
        let rects = layout.rects(100, 40);
        assert_rect(rects[0], a, 0, 0, 50, 20);
        assert_rect(rects[1], c, 0, 20, 50, 20);
        assert_rect(rects[2], b, 50, 0, 50, 40);
        let area = |r: Rect| u64::from(r.width) * u64::from(r.height);
        assert_eq!(rects.iter().map(|(_, r)| area(*r)).sum::<u64>(), 4000);
        assert!(
            rects
                .iter()
                .all(|(_, r)| r.x + r.width <= 100 && r.y + r.height <= 40)
        );
        assert_eq!(layout.visible_rects(100, 40).len(), 3);
        layout.zoom_active();
        assert_rect(layout.visible_rects(100, 40)[0], a, 0, 0, 100, 40);
        let mut wide = PaneLayout::new(a);
        wide.split(a, b, Axis::Horizontal, 0.9).expect("split");
        let clamped = wide.rects_with_minimums(100, 10, 10, 10);
        assert_rect(clamped[0], a, 0, 0, 90, 10);
        assert_rect(clamped[1], b, 90, 0, 10, 10);
        let tiny = wide.rects_with_minimums(10, 0, 10, 10);
        assert_rect(tiny[0], a, 0, 0, 5, 0);
        assert_rect(tiny[1], b, 5, 0, 5, 0);
    }
}
