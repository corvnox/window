// SPDX-License-Identifier: GPL-3.0-or-later

use super::fixtures::{anim_with_start, group, pipeline};
use crate::effects::pipeline::{Event, ReverseMode};
use crate::effects::scheduler::*;

#[test]
fn reverse_yes_and_after_ms() {
    let mut reversed = anim_with_start(vec![Event::Bell]);
    reversed.duration_ms = Some(1000);
    reversed.loops = 0;
    reversed.reverse = ReverseMode::Yes;
    reversed.step_ms = Some(500);
    let mut scheduler = Scheduler::new(&pipeline(vec![group(reversed)]), 8);
    scheduler.handle_event(0, &Event::Bell);
    scheduler.tick(250);
    let reversed_state = scheduler.group(0).expect("reversed");
    assert!(reversed_state.reversed);
    assert!((reversed_state.raw_progress - 0.75).abs() < 1.0e-6);
    assert!((reversed_state.progress - 0.75).abs() < 1.0e-6);

    let mut delayed = anim_with_start(vec![Event::Bell]);
    delayed.duration_ms = Some(1000);
    delayed.loops = 0;
    delayed.reverse = ReverseMode::AfterMs(400);
    delayed.step_ms = Some(500);
    let mut scheduler = Scheduler::new(&pipeline(vec![group(delayed)]), 8);
    scheduler.handle_event(0, &Event::Bell);
    // The reverse threshold is a wake-up deadline even off the step grid.
    assert_eq!(scheduler.next_deadline_ms(), Some(400));
    scheduler.tick(250);
    let delayed_state = scheduler.group(0).expect("delayed");
    assert!(!delayed_state.reversed);
    assert!((delayed_state.raw_progress - 0.25).abs() < 1.0e-6);
    scheduler.tick(700);
    let delayed_state = scheduler.group(0).expect("delayed");
    assert!(delayed_state.reversed);
    assert!((delayed_state.raw_progress - 0.3).abs() < 1.0e-6);
    assert_eq!(scheduler.next_deadline_ms(), Some(1000));
}
