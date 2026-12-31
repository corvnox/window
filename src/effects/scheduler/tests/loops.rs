// SPDX-License-Identifier: GPL-3.0-or-later

use super::fixtures::{anim_with_start, group, pipeline};
use crate::effects::pipeline::Event;
use crate::effects::scheduler::*;

#[test]
fn loops_finite_and_infinite() {
    let mut finite = anim_with_start(vec![Event::Bell]);
    finite.duration_ms = Some(100);
    finite.loops = 2;
    let mut infinite = anim_with_start(vec![Event::Bell]);
    infinite.duration_ms = Some(100);
    infinite.loops = 0;
    let mut scheduler = Scheduler::new(&pipeline(vec![group(finite), group(infinite)]), 8);
    scheduler.handle_event(0, &Event::Bell);
    assert_eq!(scheduler.group(0).expect("finite").deadline_ms, Some(200));
    assert_eq!(scheduler.group(1).expect("infinite").deadline_ms, None);

    scheduler.tick(150);
    let finite_state = scheduler.group(0).expect("finite");
    assert!((finite_state.progress - 0.5).abs() < 1.0e-6);
    assert_eq!(finite_state.loops_completed, 1);
    let infinite_state = scheduler.group(1).expect("infinite");
    assert!((infinite_state.progress - 0.5).abs() < 1.0e-6);

    scheduler.tick(1250);
    assert!(!scheduler.group(0).expect("finite").active);
    let infinite_state = scheduler.group(1).expect("infinite");
    assert!(infinite_state.active);
    assert!((infinite_state.progress - 0.5).abs() < 1.0e-6);
    assert_eq!(infinite_state.loops_completed, 12);
}
