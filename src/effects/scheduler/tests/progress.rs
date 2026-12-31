// SPDX-License-Identifier: GPL-3.0-or-later

use super::fixtures::{anim_with_start, group, pipeline};
use crate::effects::pipeline::{Curve, Event, StepPosition};
use crate::effects::scheduler::*;

#[test]
fn progress_applies_curves_and_clamps() {
    let mut linear = anim_with_start(vec![Event::Bell]);
    linear.duration_ms = Some(1000);
    linear.loops = 0;
    let mut ease_in = linear.clone();
    ease_in.curve = Curve::EaseIn;
    let mut steps = linear.clone();
    steps.curve = Curve::Steps {
        count: 4,
        position: StepPosition::JumpEnd,
    };
    let mut scheduler = Scheduler::new(
        &pipeline(vec![group(linear), group(ease_in), group(steps)]),
        8,
    );
    scheduler.handle_event(0, &Event::Bell);
    scheduler.tick(250);
    let linear_progress = scheduler.group(0).expect("linear").progress;
    let eased_progress = scheduler.group(1).expect("ease").progress;
    let stepped_progress = scheduler.group(2).expect("steps").progress;
    assert!((linear_progress - 0.25).abs() < 1.0e-6);
    assert!(eased_progress < linear_progress);
    assert_eq!(stepped_progress, 0.25);
    assert_eq!(scheduler.group(1).expect("ease").raw_progress, 0.25);
}

#[test]
fn duration_without_stop_auto_stops() {
    let mut animation = anim_with_start(vec![Event::Bell]);
    animation.duration_ms = Some(300);
    animation.loops = 1;
    let mut scheduler = Scheduler::new(&pipeline(vec![group(animation)]), 8);
    scheduler.handle_event(50, &Event::Bell);
    assert_eq!(scheduler.group(0).expect("group").deadline_ms, Some(350));
    assert!(scheduler.tick(349));
    assert!(!scheduler.tick(350));
}

#[test]
fn active_group_states_snapshot_progress_and_elapsed() {
    let mut animation = anim_with_start(vec![Event::Bell]);
    animation.duration_ms = Some(1000);
    animation.loops = 0;
    let mut scheduler = Scheduler::new(&pipeline(vec![group(animation)]), 8);
    scheduler.handle_event(2000, &Event::Bell);
    scheduler.tick(2250);
    let states = scheduler.active_group_states();
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].index, 0);
    assert!((states[0].progress - 0.25).abs() < 1.0e-6);
    assert!((states[0].elapsed_seconds - 0.25).abs() < 1.0e-6);
}
