// SPDX-License-Identifier: GPL-3.0-or-later

//! Search layout geometry tests.

use crate::panes::Rect;

use super::layout::SearchLayout;

#[test]
fn search_buttons_fit_pane_and_have_distinct_hits() {
    let pane = Rect::new(20, 15, 101, 80);
    let layout = SearchLayout::new(pane, 2.0).unwrap();
    assert_eq!(layout.panel.x, pane.x);
    assert_eq!(layout.panel.width, pane.width);
    assert_eq!(layout.panel.height, pane.height);
    for (index, rect) in layout.buttons.iter().enumerate() {
        assert_eq!(
            layout.hit(f64::from(rect.x), f64::from(rect.y)),
            Some(index)
        );
    }
    assert_eq!(layout.hit(20.0, 15.0), None);
    assert!(SearchLayout::new(Rect::new(0, 0, 0, 0), 1.0).is_none());
}

#[test]
fn search_options_fit_small_panes() {
    let pane = Rect::new(10, 20, 3, 3);
    let layout = SearchLayout::new(pane, 1.0).unwrap();
    assert_eq!(layout.input_height, 1);
    for (index, rect) in layout.buttons.iter().enumerate() {
        assert!(rect.width > 0 && rect.height > 0);
        assert!(rect.x + rect.width <= pane.x + pane.width);
        assert!(rect.y + rect.height <= pane.y + pane.height);
        assert_eq!(
            layout.hit(f64::from(rect.x), f64::from(rect.y)),
            Some(index)
        );
    }
    assert!(SearchLayout::new(Rect::new(0, 0, 2, 2), 1.0).is_none());
}
