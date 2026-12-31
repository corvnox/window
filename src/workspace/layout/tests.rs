// SPDX-License-Identifier: GPL-3.0-or-later

use crate::panes::{Axis, PaneId, PaneLayout};

use super::{LayoutStore, PaneShape};

#[test]
fn shape_roundtrip_preserves_tree_and_ratios() {
    let (a, b, c) = (PaneId::new(1), PaneId::new(2), PaneId::new(3));
    let mut layout = PaneLayout::new(a);
    layout.split(a, b, Axis::Horizontal, 0.4).unwrap();
    layout.split(b, c, Axis::Vertical, 0.6).unwrap();
    let shape = PaneShape::from_layout(&layout, 8).unwrap();
    assert_eq!(shape.pane_count(), 3);
    let rebuilt = shape
        .to_layout(&[PaneId::new(1), PaneId::new(3), PaneId::new(2)])
        .unwrap();
    assert_eq!(rebuilt.panes().count(), 3);
    assert_eq!(rebuilt.panes().collect::<Vec<_>>(), [a, c, b]);
    assert!(shape.to_layout(&[a, b]).is_none());
    assert!(PaneShape::from_layout(&layout, 2).is_none());
}

#[test]
fn shape_sanitizes_and_rejects_bad_leaves() {
    let mut shape = PaneShape::Split {
        axis: super::SplitAxis::Horizontal,
        ratio: 4.0,
        first: Box::new(PaneShape::Leaf(0)),
        second: Box::new(PaneShape::Leaf(1)),
    };
    assert!(shape.sanitize(2));
    match &shape {
        PaneShape::Split { ratio, .. } => assert!((*ratio - 0.9).abs() < 1.0e-6),
        _ => panic!("split expected"),
    }
    let mut bad = PaneShape::Split {
        axis: super::SplitAxis::Vertical,
        ratio: 0.5,
        first: Box::new(PaneShape::Leaf(1)),
        second: Box::new(PaneShape::Leaf(0)),
    };
    assert!(!bad.sanitize(4));
    let mut too_many = PaneShape::Split {
        axis: super::SplitAxis::Vertical,
        ratio: 0.5,
        first: Box::new(PaneShape::Leaf(0)),
        second: Box::new(PaneShape::Leaf(1)),
    };
    assert!(!too_many.sanitize(1));
}

#[test]
fn layout_store_is_named_and_bounded() {
    let shape = PaneShape::Leaf(0);
    let mut store = LayoutStore::new(2);
    assert!(store.save("  work  ", shape.clone()));
    assert!(!store.save("   \u{1b}", shape.clone()));
    assert!(!store.is_empty());
    assert!(store.save("two", shape.clone()));
    assert!(store.save("three", shape));
    assert_eq!(store.len(), 2);
    assert_eq!(store.names(), ["two", "three"]);
    assert!(store.get("work").is_none());
    assert!(store.get("two").is_some());
    assert_eq!(store.next_layout().map(PaneShape::pane_count), Some(1));
    assert_eq!(store.next_layout().map(PaneShape::pane_count), Some(1));
}
