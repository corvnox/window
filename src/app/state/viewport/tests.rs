// SPDX-License-Identifier: GPL-3.0-or-later

//! Viewport wheel and scroll anchoring tests.

use std::collections::HashMap;

use crate::panes::PaneId;

use super::anchor::{adjust_for_scroll, adjust_pane_offset};
use super::wheel::accumulate_wheel;

#[test]
fn scroll_clamps_and_anchors_during_output() {
    assert_eq!(accumulate_wheel(0.0, 3.0, 0, 10), (3, 0.0));
    assert_eq!(accumulate_wheel(0.0, 5.0, 8, 10), (10, 0.0));
    assert_eq!(accumulate_wheel(0.0, -2.0, 4, 10), (2, 0.0));
    assert_eq!(accumulate_wheel(0.0, -5.0, 1, 10), (0, 0.0));
    assert_eq!(adjust_for_scroll(0, -5, 20), 0);
    assert_eq!(adjust_for_scroll(3, -2, 20), 5);
    assert_eq!(adjust_for_scroll(3, 1, 20), 2);
    assert_eq!(adjust_for_scroll(15, 0, 10), 10);
}

#[test]
fn fractional_wheel_accumulates_and_clamps() {
    let (offset, rem) = accumulate_wheel(0.0, 0.5, 0, 10);
    assert_eq!((offset, rem), (0, 0.5));
    let (offset, rem) = accumulate_wheel(rem, 0.5, offset, 10);
    assert_eq!((offset, rem), (1, 0.0));
    let (offset, rem) = accumulate_wheel(0.25, 100.0, offset, 10);
    assert_eq!((offset, rem), (10, 0.0));
    let (offset, rem) = accumulate_wheel(0.0, -100.0, offset, 10);
    assert_eq!((offset, rem), (0, 0.0));
    assert_eq!(accumulate_wheel(0.5, 1.0, 0, 0), (0, 0.0));
    assert_eq!(accumulate_wheel(f64::NAN, f64::NAN, 3, 10), (3, 0.0));
}

#[test]
fn pane_offsets_adjust_and_drop_at_zero() {
    let pane = PaneId::new(1);
    let mut offsets = HashMap::new();
    offsets.insert(pane, 2);
    assert!(adjust_pane_offset(&mut offsets, pane, -3, 10));
    assert_eq!(offsets.get(&pane), Some(&5));
    assert!(adjust_pane_offset(&mut offsets, pane, 5, 10));
    assert!(!offsets.contains_key(&pane));
    assert!(!adjust_pane_offset(&mut offsets, pane, -1, 10));
}
