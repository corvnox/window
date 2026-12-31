// SPDX-License-Identifier: GPL-3.0-or-later

use super::fixtures::{anim_with_start, group, pipeline};
use crate::effects::pipeline::{Event, StopCondition};
use crate::effects::scheduler::*;

#[test]
fn toggle_flips_state_and_stop_event_deactivates() {
    let mut animation = anim_with_start(vec![]);
    animation.toggle_events = vec![Event::FocusIn];
    animation.stop = StopCondition::OnEvent(Event::FocusOut);
    animation.duration_ms = Some(500);
    animation.loops = 0;
    let mut scheduler = Scheduler::new(&pipeline(vec![group(animation)]), 8);
    scheduler.handle_event(100, &Event::FocusIn);
    assert!(scheduler.is_active());
    scheduler.tick(350);
    assert!((scheduler.group(0).expect("group").progress - 0.5).abs() < 1.0e-6);
    scheduler.handle_event(400, &Event::FocusIn);
    assert!(!scheduler.is_active());
    scheduler.handle_event(500, &Event::FocusIn);
    assert!(scheduler.is_active());
    scheduler.handle_event(600, &Event::FocusOut);
    assert!(!scheduler.is_active());
}

#[test]
fn no_duration_is_static_and_has_no_deadline() {
    let animation = anim_with_start(vec![Event::Bell]);
    let mut scheduler = Scheduler::new(&pipeline(vec![group(animation)]), 8);
    scheduler.handle_event(1000, &Event::Bell);
    scheduler.tick(5000);
    let state = scheduler.group(0).expect("group");
    assert!(state.active);
    assert_eq!(state.progress, 1.0);
    assert_eq!(state.duration_ms, None);
    assert_eq!(scheduler.next_deadline_ms(), None);
}
