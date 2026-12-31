// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::TabsConfig;
use crate::panes::Rect;

use super::super::{TabBarHit, layout_tab_bar, layout_tabs};
use super::fixtures::kitty_spec;

#[test]
fn lays_out_tabs_until_window_edge() {
    let tabs = layout_tabs(800, 3, 1, 180, 28);
    assert_eq!(tabs.len(), 3);
    assert!(tabs[1].active);
    assert_eq!((tabs[0].x, tabs[0].width, tabs[0].height), (0, 180, 28));
    assert_eq!(tabs[2].x, 360);
    assert!(layout_tabs(800, 0, 0, 180, 28).is_empty());
}

#[test]
fn new_button_reserves_right_space_without_overlapping_slots() {
    let bar = Rect::new(0, 0, 800, 36);
    let geometry = layout_tab_bar(&kitty_spec(bar, 3, TabsConfig::default(), true));
    let button = geometry.new_button.expect("new button shown");
    assert_eq!(button.width, button.height);
    assert_eq!(button.x + button.width, 800 - 14);
    assert_eq!(button.y, geometry.pill_top);
    let mut visible = 0;
    for slot in &geometry.slots {
        if slot.pill.width > 0 {
            visible += 1;
            assert!(slot.pill.x + slot.pill.width <= button.x);
            assert!(slot.slot.x + slot.slot.width <= button.x);
            assert_eq!(slot.slot.y, bar.y);
            assert_eq!(slot.slot.height, bar.height);
        }
    }
    assert_eq!(visible, 3);
    let hit = geometry.hit(
        f64::from(button.x) + f64::from(button.width) / 2.0,
        f64::from(button.y) + f64::from(button.height) / 2.0,
    );
    assert_eq!(hit, Some(TabBarHit::NewTab));
}

#[test]
fn hiding_new_button_lets_slots_use_full_width() {
    let bar = Rect::new(0, 0, 800, 36);
    let tabs = TabsConfig {
        show_new_button: false,
        ..TabsConfig::default()
    };
    let geometry = layout_tab_bar(&kitty_spec(bar, 3, tabs, true));
    assert!(geometry.new_button.is_none());
    for slot in &geometry.slots {
        assert!(slot.pill.width > 0);
        assert!(slot.pill.x + slot.pill.width <= bar.width - 14);
    }
}

#[test]
fn close_buttons_follow_config_and_skin() {
    let bar = Rect::new(0, 0, 800, 36);
    let hidden_config = TabsConfig {
        show_close_button: false,
        ..TabsConfig::default()
    };
    let hidden = layout_tab_bar(&kitty_spec(bar, 3, hidden_config, true));
    assert!(hidden.slots.iter().all(|slot| slot.close.is_none()));
    let skin_hidden = layout_tab_bar(&kitty_spec(bar, 3, TabsConfig::default(), false));
    assert!(skin_hidden.slots.iter().all(|slot| slot.close.is_none()));
    let shown = layout_tab_bar(&kitty_spec(bar, 3, TabsConfig::default(), true));
    for slot in &shown.slots {
        let close = slot.close.expect("close button shown");
        assert!(close.width >= 14 && close.height >= 14);
        assert!(close.x >= slot.pill.x);
        assert!(close.x + close.width <= slot.pill.x + slot.pill.width);
        assert!(close.y >= slot.pill.y);
        assert!(close.y + close.height <= slot.pill.y + slot.pill.height);
        assert!(slot.text.x + slot.text.width <= close.x);
    }
}
