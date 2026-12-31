// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::{Duration, Instant};

use crate::config::{CursorStyle, MotionConfig};

use super::clock::{blink_animates, cursor_phase, next_cursor_wake};

#[test]
fn phase_wraps_within_unit_interval() {
    assert_eq!(cursor_phase(0, 1000, true), 0.0);
    assert_eq!(cursor_phase(500, 1000, true), 0.5);
    assert_eq!(cursor_phase(1500, 1000, true), 0.5);
    assert_eq!(cursor_phase(500, 0, true), 0.0);
    assert_eq!(cursor_phase(500, 1000, false), 0.0);
}

#[test]
fn animation_respects_style_blink_and_reduced_motion() {
    let motion = MotionConfig::default();
    assert!(blink_animates(CursorStyle::Compress, true, &motion));
    assert!(blink_animates(CursorStyle::Blink, true, &motion));
    assert!(blink_animates(CursorStyle::Expand, true, &motion));
    assert!(!blink_animates(CursorStyle::Steady, true, &motion));
    assert!(!blink_animates(CursorStyle::Compress, false, &motion));
    let reduced = MotionConfig {
        reduced: true,
        ..MotionConfig::default()
    };
    assert!(!blink_animates(CursorStyle::Compress, true, &reduced));
}

#[test]
fn next_wake_advances_only_while_active() {
    let now = Instant::now();
    assert_eq!(next_cursor_wake(now, false), None);
    assert_eq!(
        next_cursor_wake(now, true),
        Some(now + Duration::from_millis(33))
    );
}
