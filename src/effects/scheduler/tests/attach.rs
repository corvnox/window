// SPDX-License-Identifier: GPL-3.0-or-later

use super::fixtures::{anim_with_start, group, pipeline};
use crate::effects::pipeline::{AnimationConfig, Event, StopCondition};
use crate::effects::scheduler::*;

#[test]
fn attach_group_mirrors_previous_group_lifecycle() {
    let mut first = anim_with_start(vec![Event::Bell]);
    first.stop = StopCondition::AfterMs(200);
    first.duration_ms = Some(200);
    let mut second = anim_with_start(vec![Event::FocusIn]);
    second.duration_ms = Some(400);
    second.loops = 0;
    let mut attached = group(second);
    attached.attach = true;
    let mut scheduler = Scheduler::new(&pipeline(vec![group(first), attached]), 8);
    assert!(scheduler.active_groups().is_empty());

    scheduler.handle_event(1000, &Event::Bell);
    assert_eq!(scheduler.active_groups(), vec![0, 1]);
    assert_eq!(scheduler.group(1).expect("group").started_at_ms, 1000);
    assert_eq!(scheduler.group(1).expect("group").deadline_ms, None);

    scheduler.tick(1100);
    assert_eq!(scheduler.group(1).expect("group").elapsed_ms, 100);
    assert!((scheduler.group(1).expect("group").progress - 0.25).abs() < 1.0e-6);

    // Events that start the attached group directly are ignored while attached.
    scheduler.handle_event(1150, &Event::FocusIn);
    assert_eq!(scheduler.group(1).expect("group").started_at_ms, 1000);

    // The attached group does not auto-stop itself; it stops with its parent.
    scheduler.tick(1200);
    assert_eq!(scheduler.active_groups(), vec![]);
    assert!(!scheduler.group(1).expect("group").active);
}

#[test]
fn attach_chain_mirrors_three_groups() {
    let mut first = anim_with_start(vec![Event::Bell]);
    first.stop = StopCondition::AfterMs(100);
    let second = AnimationConfig {
        duration_ms: Some(100),
        ..AnimationConfig::default()
    };
    let third = AnimationConfig {
        duration_ms: Some(100),
        ..AnimationConfig::default()
    };
    let mut g2 = group(second);
    g2.attach = true;
    let mut g3 = group(third);
    g3.attach = true;
    let mut scheduler = Scheduler::new(&pipeline(vec![group(first), g2, g3]), 8);
    scheduler.handle_event(0, &Event::Bell);
    assert_eq!(scheduler.active_groups(), vec![0, 1, 2]);
    scheduler.tick(50);
    assert_eq!(scheduler.group(2).expect("group").elapsed_ms, 50);
    scheduler.tick(100);
    assert!(scheduler.active_groups().is_empty());
}
