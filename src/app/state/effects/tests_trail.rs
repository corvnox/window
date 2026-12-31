// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor trail tracker, wake scheduling and user event tests.

use std::time::{Duration, Instant};

use crate::effects::EffectEvent;

use super::event::user_effect_event;
use super::trail::CursorTrailTracker;
use super::wake::next_effects_wake;

#[test]
fn tracker_emits_move_only_after_initial_edge_and_updates_history() {
    let mut tracker = CursorTrailTracker::default();
    assert!(!tracker.update(Some([0.1, 0.2, 0.3, 0.1]), 0.5));
    assert_eq!(
        tracker.change_time(),
        0.0,
        "first edge only seeds the track"
    );
    assert!(!tracker.update(Some([0.1, 0.2, 0.3, 0.1]), 1.0));
    assert!(tracker.update(Some([0.2, 0.3, 0.4, 0.2]), 1.25));
    assert_eq!(tracker.edge(), Some([0.2, 0.3, 0.4, 0.2]));
    assert_eq!(tracker.prev_edge(), Some([0.1, 0.2, 0.3, 0.1]));
    assert!((tracker.change_time() - 1.25).abs() < 1.0e-6);

    assert!(tracker.update(Some([0.25, 0.35, 0.45, 0.25]), 1.5));
    assert_eq!(tracker.prev_edge(), Some([0.2, 0.3, 0.4, 0.2]));
    assert!((tracker.change_time() - 1.5).abs() < 1.0e-6);
}

#[test]
fn tracker_hides_without_event_and_reemits_when_visible_again() {
    let mut tracker = CursorTrailTracker::default();
    tracker.update(Some([0.1, 0.2, 0.3, 0.1]), 0.5);
    tracker.update(Some([0.2, 0.3, 0.4, 0.2]), 1.0);
    assert!(!tracker.update(None, 1.5));
    assert_eq!(tracker.edge(), None);
    assert_eq!(tracker.prev_edge(), None);
    assert!(tracker.update(Some([0.3, 0.4, 0.5, 0.3]), 2.0));
    assert_eq!(tracker.edge(), Some([0.3, 0.4, 0.5, 0.3]));
    assert_eq!(tracker.prev_edge(), None);
    assert!((tracker.change_time() - 2.0).abs() < 1.0e-6);
}

#[test]
fn tracker_clear_resets_state_and_sanitizes_clock() {
    let mut tracker = CursorTrailTracker::default();
    tracker.update(Some([0.1, 0.2, 0.3, 0.1]), 0.0);
    let moved = tracker.update(Some([0.2, 0.3, 0.4, 0.2]), -1.0);
    assert!(moved);
    assert!(tracker.change_time() > 0.0);
    tracker.clear();
    assert_eq!(tracker, CursorTrailTracker::default());
    assert_eq!(tracker.change_time(), 0.0);
}

#[test]
fn effects_wake_keeps_idle_loop_and_honors_future_and_due_deadlines() {
    let now = Instant::now();
    let base = now + Duration::from_millis(500);
    let (wake, redraw) = next_effects_wake(now, base, None);
    assert_eq!(wake, base, "no effects must keep the normal idle wake");
    assert!(!redraw);

    let future = now + Duration::from_millis(8);
    let (wake, redraw) = next_effects_wake(now, base, Some(future));
    assert_eq!(wake, future, "future animation step becomes the wake");
    assert!(!redraw);

    let later = now + Duration::from_millis(40);
    let base_soon = now + Duration::from_millis(2);
    let (wake, redraw) = next_effects_wake(now, base_soon, Some(later));
    assert_eq!(wake, base_soon, "an imminent reload is never delayed");
    assert!(!redraw);

    let due = now;
    let (wake, redraw) = next_effects_wake(now, base, Some(due));
    assert!(redraw, "a due animation step requests a redraw");
    assert_eq!(wake, now + Duration::from_millis(1));
}

#[test]
fn user_event_names_validate_and_emit_payload() {
    assert_eq!(
        user_effect_event("demo"),
        Some(EffectEvent::User("demo".to_owned()))
    );
    assert_eq!(
        user_effect_event("demo.event-2"),
        Some(EffectEvent::User("demo.event-2".to_owned()))
    );
    assert!(user_effect_event("").is_none());
    assert!(user_effect_event("bad name").is_none());
    assert!(user_effect_event("../escape").is_none());
}
