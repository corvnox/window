// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::config::QuakeConfig;
use crate::panes::Rect;

#[test]
fn quake_geometry_anchors_hits_and_toggles() {
    let config = QuakeConfig {
        enabled: true,
        width_percent: 80,
        height_percent: 40,
        top: false,
        focus_on_show: false,
    };
    let geo = QuakeGeometry::compute(1000, 500, &config).unwrap();
    assert_eq!(geo.rect, Rect::new(100, 300, 800, 200));
    assert!(geo.hit(100.0, 300.0));
    assert!(!geo.hit(99.0, 300.0));
    assert!(QuakeGeometry::compute(0, 500, &config).is_none());
    let mut state = QuakeState::default();
    state.configure(1000, 500, &config);
    assert!(!state.focus_on_show());
    assert!(state.toggle(true));
    assert!(!state.toggle(true));
    assert!(state.toggle(true));
    assert!(state.hit(500.0, 400.0));
    assert_eq!(state.geometry(), Some(geo));
    let disabled = QuakeConfig {
        enabled: false,
        ..config
    };
    state.configure(1000, 500, &disabled);
    assert!(!state.is_visible());
    assert!(!state.toggle(false));
}
