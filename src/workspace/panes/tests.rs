// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::PanesConfig;
use crate::panes::{Axis, PaneId, PaneLayout, Rect};

use super::*;

#[test]
fn divider_handles_and_drag_ratios_clamp() {
    let (a, b, c) = (PaneId::new(1), PaneId::new(2), PaneId::new(3));
    let mut layout = PaneLayout::new(a);
    layout.split(a, b, Axis::Horizontal, 0.5).unwrap();
    layout.split(b, c, Axis::Vertical, 0.5).unwrap();
    let handles = divider_handles(&layout, 200, 100, 6);
    assert_eq!(handles.len(), 2);
    let root = &handles[0];
    assert_eq!(root.path, Vec::<bool>::new());
    assert_eq!(root.axis, Axis::Horizontal);
    assert_eq!(root.rect.width, 6);
    assert!(hit_divider(&handles, 100.0, 50.0).is_some());
    assert_eq!(hit_divider(&handles, 5.0, 5.0), None);
    let drag = DividerDrag::from_handle(root);
    assert_eq!(drag.ratio_at(0.0, 0.0), 0.1);
    assert_eq!(drag.ratio_at(200.0, 0.0), 0.9);
    assert_eq!(drag.ratio_at(100.0, 0.0), 0.5);
    assert_eq!(
        drag_ratio(&Rect::new(0, 0, 0, 0), Axis::Vertical, 1.0, 1.0),
        0.5
    );
    let target = resize_target(Direction::Right, 0.5, 0.2);
    assert!((target - 0.7).abs() < 1.0e-6);
    assert_eq!(resize_target(Direction::Left, 0.15, 0.5), 0.1);
    let config = PanesConfig::default();
    assert!(config.per_pane_zoom);
    assert!(config.keyboard_step > 0.0);
}
