// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::layout::{Axis, LayoutNode, PaneError, PaneId, PaneLayout};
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
