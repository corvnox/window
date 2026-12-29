// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::effects::pipeline::{
    AnimationConfig, Curve, Event, Group, MAX_ANIMATION_STEP_MS, OutputTexture, Pipeline,
    ReverseMode, StopCondition,
};
use crate::effects::vars::VarMap;

fn group(animation: AnimationConfig) -> Group {
    Group {
        shaders: vec!["a".to_owned()],
        vars: VarMap::new(),
        animation,
        attach: false,
        output_texture: OutputTexture::Default,
    }
}

fn pipeline(groups: Vec<Group>) -> Pipeline {
    Pipeline {
        textures: Pipeline::default_textures(),
        vars: VarMap::new(),
        groups,
    }
}

fn anim_with_start(events: Vec<Event>) -> AnimationConfig {
    AnimationConfig {
        start_events: events,
        ..AnimationConfig::default()
    }
}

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
        position: crate::effects::pipeline::StepPosition::JumpEnd,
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
