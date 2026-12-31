// SPDX-License-Identifier: GPL-3.0-or-later

use crate::panes::Rect;

use super::super::layout_menu;
use super::fixtures::entries;

#[test]
fn lays_out_items_with_padding_and_clips_to_width() {
    let items = layout_menu(entries(), 400, 24, 1);
    assert!(!items.is_empty());
    assert_eq!(items[0].rect.x, 0);
    assert!(items[0].rect.y > 0);
    assert_eq!(items[0].rect.height, 24);
    for pair in items.windows(2) {
        assert!(pair[1].rect.x > pair[0].rect.x);
    }
    for item in &items {
        assert!(item.rect.x.saturating_add(item.rect.width) <= 400);
    }
    let all = layout_menu(entries(), 100_000, 24, 1);
    assert_eq!(all.len(), entries().len());
}

#[test]
fn empty_inputs_produce_no_items() {
    assert!(layout_menu(&[], 400, 24, 1).is_empty());
    assert!(layout_menu(entries(), 0, 24, 1).is_empty());
    assert!(layout_menu(entries(), 400, 0, 1).is_empty());
    let wide = layout_menu(entries(), 4, 24, 1);
    assert!(wide.iter().all(|item| item.rect.x + item.rect.width <= 4));
    let _ = Rect::new(0, 0, 1, 1);
}
