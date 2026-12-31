// SPDX-License-Identifier: GPL-3.0-or-later

use super::fixtures::{anim_with_start, group, pipeline};
use crate::effects::pipeline::{Event, MAX_ANIMATION_STEP_MS};
use crate::effects::scheduler::*;

#[test]
fn default_step_is_clamped_and_used_when_group_has_none() {
    let mut animation = anim_with_start(vec![Event::Bell]);
    animation.duration_ms = Some(100);
    animation.loops = 0;
    let mut scheduler = Scheduler::new(&pipeline(vec![group(animation)]), 0);
    scheduler.handle_event(0, &Event::Bell);
    assert_eq!(scheduler.next_deadline_ms(), Some(1));

    let mut animation = anim_with_start(vec![Event::Bell]);
    animation.duration_ms = Some(5000);
    animation.loops = 0;
    let mut scheduler = Scheduler::new(&pipeline(vec![group(animation)]), 5000);
    scheduler.handle_event(0, &Event::Bell);
    assert_eq!(
        scheduler.next_deadline_ms(),
        Some(u64::from(MAX_ANIMATION_STEP_MS))
    );
}
