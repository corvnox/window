// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::layout::{Axis, PaneError, PaneId, PaneLayout};
use super::*;

#[test]
fn zoom_toggles_switches_and_clears() {
    let (a, b, c) = (PaneId::new(1), PaneId::new(2), PaneId::new(3));
    let mut layout = PaneLayout::new(a);
    layout.split(a, b, Axis::Horizontal, 0.5).expect("split");
    assert_eq!(layout.zoom(), None);
    assert!(!layout.is_zoomed());
    assert_eq!(layout.toggle_zoom(), Some(a));
    assert!(layout.is_zoomed());
    assert_eq!(layout.toggle_zoom(), None);
    assert_eq!(layout.zoom_active(), a);
    layout.set_active(b).expect("active");
    assert_eq!(layout.toggle_zoom(), Some(b));
    layout.clear_zoom();
    layout.set_zoom(Some(b)).expect("zoom");
    layout.split(b, c, Axis::Vertical, 0.5).expect("split");
    assert_eq!(layout.zoom(), None);
    layout.set_zoom(Some(c)).expect("zoom");
    assert_eq!(layout.close(c), Some(b));
    assert_eq!(layout.zoom(), None);
    let missing = layout.set_zoom(Some(PaneId::new(9)));
    assert_eq!(missing, Err(PaneError::PaneNotFound(PaneId::new(9))));
    assert_eq!(layout.visible_rects(80, 20), layout.rects(80, 20));
}

#[test]
fn rect_contains_half_open_points() {
    let rect = Rect::new(10, 20, 30, 40);
    assert!(rect.contains_point(10.0, 20.0));
    assert!(rect.contains_point(39.9, 59.9));
    assert!(!rect.contains_point(40.0, 20.0));
    assert!(!rect.contains_point(10.0, 60.0));
    assert!(!rect.contains_point(9.99, 20.0));
    assert!(!rect.contains_point(f64::NAN, 20.0));
    assert!(!Rect::new(0, 0, 0, 10).contains_point(0.0, 0.0));
}
