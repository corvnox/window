// SPDX-License-Identifier: GPL-3.0-or-later

use super::fixtures::{anim_with_start, group, pipeline};
use crate::effects::pipeline::{Event, StopCondition};
use crate::effects::scheduler::*;

#[test]
fn start_event_activates_and_auto_stop_deactivates() {
    let mut animation = anim_with_start(vec![Event::Bell]);
    animation.stop = StopCondition::AfterMs(100);
    animation.step_ms = Some(10);
    let mut scheduler = Scheduler::new(&pipeline(vec![group(animation)]), 8);
    assert!(!scheduler.is_active());
    scheduler.handle_event(1000, &Event::Bell);
    assert_eq!(scheduler.active_groups(), vec![0]);
    assert_eq!(scheduler.group(0).expect("group").started_at_ms, 1000);
    assert_eq!(scheduler.group(0).expect("group").duration_ms, Some(100));
    assert_eq!(scheduler.group(0).expect("group").deadline_ms, Some(1100));
    assert_eq!(scheduler.next_deadline_ms(), Some(1010));

    assert!(scheduler.tick(1050));
    assert_eq!(scheduler.group(0).expect("group").elapsed_ms, 50);
    assert!((scheduler.group(0).expect("group").progress - 0.5).abs() < 1.0e-6);
    assert_eq!(scheduler.next_deadline_ms(), Some(1060));

    assert!(!scheduler.tick(1100));
    assert!(scheduler.active_groups().is_empty());
    assert_eq!(scheduler.next_deadline_ms(), None);
    assert_eq!(scheduler.group(0).expect("group").deadline_ms, None);
}

#[test]
fn next_deadline_advances_by_step_and_lands_on_stop() {
    let mut animation = anim_with_start(vec![Event::Bell]);
    animation.stop = StopCondition::AfterMs(20);
    animation.step_ms = Some(8);
    let mut scheduler = Scheduler::new(&pipeline(vec![group(animation)]), 8);
    scheduler.tick(1000);
    scheduler.handle_event(1000, &Event::Bell);
    assert_eq!(scheduler.next_deadline_ms(), Some(1008));
    scheduler.tick(1008);
    assert_eq!(scheduler.next_deadline_ms(), Some(1016));
    scheduler.tick(1016);
    assert_eq!(scheduler.next_deadline_ms(), Some(1020));
    scheduler.tick(1019);
    assert_eq!(scheduler.next_deadline_ms(), Some(1020));
    assert!(!scheduler.tick(1020));
    assert_eq!(scheduler.next_deadline_ms(), None);
}

#[test]
fn start_event_restarts_active_group() {
    let mut animation = anim_with_start(vec![Event::Bell]);
    animation.stop = StopCondition::AfterMs(720);
    let mut scheduler = Scheduler::new(&pipeline(vec![group(animation)]), 8);
    scheduler.handle_event(1000, &Event::Bell);
    scheduler.tick(1500);
    assert_eq!(scheduler.group(0).expect("group").elapsed_ms, 500);
    scheduler.handle_event(1500, &Event::Bell);
    assert_eq!(scheduler.group(0).expect("group").started_at_ms, 1500);
    assert_eq!(scheduler.group(0).expect("group").elapsed_ms, 0);
    assert_eq!(scheduler.group(0).expect("group").deadline_ms, Some(2220));
}
