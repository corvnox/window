// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::TabsConfig;
use crate::panes::Rect;

use super::super::{TabBarHit, layout_tab_bar};
use super::fixtures::kitty_spec;

#[test]
fn hit_testing_distinguishes_new_close_tab_and_outside() {
    let bar = Rect::new(0, 60, 800, 36);
    let mut spec = kitty_spec(bar, 3, TabsConfig::default(), true);
    spec.active = 1;
    let geometry = layout_tab_bar(&spec);
    let button = geometry.new_button.expect("new button");
    assert_eq!(
        geometry.hit(f64::from(button.x) + 1.0, f64::from(button.y) + 1.0),
        Some(TabBarHit::NewTab)
    );
    let close = geometry.slots[2].close.expect("close button");
    assert_eq!(
        geometry.hit(
            f64::from(close.x) + f64::from(close.width) / 2.0,
            f64::from(close.y) + f64::from(close.height) / 2.0
        ),
        Some(TabBarHit::Close(2))
    );
    let slot = geometry.slots[1].slot;
    assert_eq!(
        geometry.hit(
            f64::from(slot.x) + 2.0,
            f64::from(slot.y) + f64::from(slot.height) / 2.0
        ),
        Some(TabBarHit::Tab(1))
    );
    assert_eq!(geometry.hit(2.0, 59.0), None);
    assert_eq!(geometry.hit(799.0, 61.0), None);
}

#[test]
fn overflowing_slots_stay_indexed_and_unhit() {
    let bar = Rect::new(0, 0, 100, 36);
    let tabs = TabsConfig {
        show_new_button: false,
        ..TabsConfig::default()
    };
    let geometry = layout_tab_bar(&kitty_spec(bar, 3, tabs, true));
    assert_eq!(geometry.slots.len(), 3);
    assert!(geometry.slots[0].pill.width > 0);
    assert_eq!(geometry.slots[1].pill.width, 0);
    assert!(geometry.slots[2].close.is_none());
    assert_eq!(geometry.hit(99.0, 18.0), None);
}
