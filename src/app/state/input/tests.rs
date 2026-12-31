// SPDX-License-Identifier: GPL-3.0-or-later

//! Titlebar double-click detection tests.

use std::time::{Duration, Instant};

use winit::dpi::PhysicalPosition;

use super::titlebar::is_double_click;

fn position(x: f64, y: f64) -> PhysicalPosition<f64> {
    PhysicalPosition::new(x, y)
}

#[test]
fn double_click_requires_short_interval_and_nearby_pointer() {
    let base = Instant::now();
    let previous = Some((base, position(100.0, 10.0)));
    assert!(is_double_click(
        previous,
        base + Duration::from_millis(120),
        position(103.0, 12.0)
    ));
    assert!(is_double_click(
        previous,
        base + Duration::from_millis(400),
        position(100.0, 10.0)
    ));
    assert!(!is_double_click(
        previous,
        base + Duration::from_millis(450),
        position(100.0, 10.0)
    ));
    assert!(!is_double_click(
        previous,
        base + Duration::from_millis(100),
        position(110.0, 10.0)
    ));
    assert!(!is_double_click(None, base, position(100.0, 10.0)));
    assert!(!is_double_click(
        previous,
        base + Duration::from_millis(100),
        position(f64::NAN, 10.0)
    ));
    // A clock that appears earlier than the previous click is rejected.
    assert!(!is_double_click(
        Some((base + Duration::from_secs(1), position(100.0, 10.0))),
        base,
        position(100.0, 10.0)
    ));
}
