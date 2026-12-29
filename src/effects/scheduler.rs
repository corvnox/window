// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure, GPU-free animation scheduler for pipeline groups.
//!
//! Each group has an independent state machine driven by events and a
//! millisecond clock:
//!
//! * `animation_start` events activate (or restart) the group.
//! * `animation_stop` deactivates after `<ms>`, on the named event, or never.
//! * `animation_toggle` events flip active/inactive.
//! * `attach` groups mirror the previous group's active state and start time.
//! * `animation_duration` (or `animation_stop <ms>`) sets the cycle length.
//! * `animation_loops n` limits the number of cycles (`0` loops forever).
//! * `animation_reverse` mirrors progress (`yes`) or mirrors it after `<ms>`.
//! * `animation_curve` shapes the normalised progress.
//! * `animation_step` sets the redraw cadence returned by `next_deadline_ms`.
//!
//! `animation_progress` is the curve-shaped value in `0..=1`;
//! `raw_progress` is the same value after reverse handling but before the
//! curve. Without a duration the progress is `1.0` (static activation).

use crate::effects::pipeline::{
    AnimationConfig, Event, MAX_ANIMATION_STEP_MS, Pipeline, ReverseMode, StopCondition,
};

/// Runtime state of one group.
#[derive(Clone, Debug, PartialEq)]
pub struct GroupState {
    /// Group index in the pipeline.
    pub index: usize,
    /// Whether the group is currently active.
    pub active: bool,
    /// Activation timestamp in milliseconds.
    pub started_at_ms: u64,
    /// Elapsed milliseconds since activation.
    pub elapsed_ms: u64,
    /// Curved progress in `0..=1`.
    pub progress: f32,
    /// Progress after reverse handling, before the curve (`0..=1`).
    pub raw_progress: f32,
    /// Elapsed seconds since activation.
    pub elapsed_seconds: f32,
    /// Whether reverse handling currently mirrors the timeline.
    pub reversed: bool,
    /// Completed loop count (saturating).
    pub loops_completed: u32,
    /// Effective cycle duration in milliseconds.
    pub duration_ms: Option<u32>,
    /// Absolute auto-stop deadline in milliseconds.
    pub deadline_ms: Option<u64>,
    animation: AnimationConfig,
    attach_to: Option<usize>,
}

impl GroupState {
    fn new(
        index: usize,
        mut animation: AnimationConfig,
        attach_to: Option<usize>,
        default_step: u32,
    ) -> Self {
        let resolved_step = animation
            .step_ms
            .unwrap_or(default_step)
            .clamp(1, MAX_ANIMATION_STEP_MS);
        animation.step_ms = Some(resolved_step);
        let duration_ms = animation.duration_ms.or(match &animation.stop {
            StopCondition::AfterMs(ms) => Some(*ms),
            _ => None,
        });
        Self {
            index,
            active: false,
            started_at_ms: 0,
            elapsed_ms: 0,
            progress: 0.0,
            raw_progress: 0.0,
            elapsed_seconds: 0.0,
            reversed: false,
            loops_completed: 0,
            duration_ms,
            deadline_ms: None,
            animation,
            attach_to,
        }
    }

    fn activate(&mut self, now_ms: u64) {
        self.active = true;
        self.started_at_ms = now_ms;
        self.deadline_ms = self.compute_deadline();
        self.recompute(now_ms);
    }

    fn deactivate(&mut self) {
        self.active = false;
        self.started_at_ms = 0;
        self.elapsed_ms = 0;
        self.progress = 0.0;
        self.raw_progress = 0.0;
        self.elapsed_seconds = 0.0;
        self.reversed = false;
        self.loops_completed = 0;
        self.deadline_ms = None;
    }

    fn compute_deadline(&self) -> Option<u64> {
        if self.attach_to.is_some() {
            return None;
        }
        let mut deadline = match &self.animation.stop {
            StopCondition::AfterMs(ms) => Some(self.started_at_ms.saturating_add(u64::from(*ms))),
            _ => None,
        };
        if self.animation.loops > 0
            && let Some(duration) = self.duration_ms
        {
            let total = u64::from(duration).saturating_mul(u64::from(self.animation.loops));
            let loop_deadline = self.started_at_ms.saturating_add(total);
            deadline = Some(match deadline {
                Some(current) => current.min(loop_deadline),
                None => loop_deadline,
            });
        }
        deadline
    }

    fn recompute(&mut self, now_ms: u64) {
        let elapsed = now_ms.saturating_sub(self.started_at_ms);
        self.elapsed_ms = elapsed;
        self.elapsed_seconds = elapsed as f32 / 1000.0;
        let (base, loops_completed) = match self.duration_ms {
            None => (1.0_f64, 0),
            Some(0) => (1.0_f64, 0),
            Some(duration) => {
                let total = elapsed as f64 / f64::from(duration);
                if self.animation.loops > 0 {
                    let loops = f64::from(self.animation.loops);
                    let completed = total >= loops;
                    let value = if completed { 1.0 } else { total.fract() };
                    let count = total.floor().min(loops) as u32;
                    (value, count)
                } else {
                    let count = total.floor().min(f64::from(u32::MAX)) as u32;
                    (total.fract(), count)
                }
            }
        };
        self.reversed = match self.animation.reverse {
            ReverseMode::No => false,
            ReverseMode::Yes => true,
            ReverseMode::AfterMs(ms) => elapsed >= u64::from(ms),
        };
        let directed = if self.reversed { 1.0 - base } else { base };
        self.raw_progress = directed as f32;
        self.progress = self.animation.curve.apply(self.raw_progress);
        self.loops_completed = loops_completed;
    }
}

/// Snapshot of an active group used by the GPU runtime.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActiveGroup {
    /// Group index in its pipeline.
    pub index: usize,
    /// Curved animation progress in `0..=1`.
    pub progress: f32,
    /// Elapsed seconds since activation.
    pub elapsed_seconds: f32,
}

/// Per-pipeline animation scheduler.
#[derive(Clone, Debug)]
pub struct Scheduler {
    states: Vec<GroupState>,
    now_ms: u64,
}

impl Scheduler {
    /// Builds scheduler state from a parsed pipeline.
    #[must_use]
    pub fn new(pipeline: &Pipeline, default_step_ms: u32) -> Self {
        let default_step = default_step_ms.clamp(1, MAX_ANIMATION_STEP_MS);
        let mut states = Vec::with_capacity(pipeline.groups.len());
        for (index, group) in pipeline.groups.iter().enumerate() {
            let attach_to = if group.attach && index > 0 {
                Some(index - 1)
            } else {
                None
            };
            states.push(GroupState::new(
                index,
                group.animation.clone(),
                attach_to,
                default_step,
            ));
        }
        Self { states, now_ms: 0 }
    }

    /// Returns all group states.
    #[must_use]
    pub fn groups(&self) -> &[GroupState] {
        &self.states
    }

    /// Returns one group state by index.
    #[must_use]
    pub fn group(&self, index: usize) -> Option<&GroupState> {
        self.states.get(index)
    }

    /// Last clock value passed to `tick` or `handle_event`.
    #[must_use]
    pub const fn now_ms(&self) -> u64 {
        self.now_ms
    }

    /// Indices of active groups in ascending order.
    #[must_use]
    pub fn active_groups(&self) -> Vec<usize> {
        self.states
            .iter()
            .filter(|state| state.active)
            .map(|state| state.index)
            .collect()
    }

    /// Snapshots of active groups in ascending order.
    #[must_use]
    pub fn active_group_states(&self) -> Vec<ActiveGroup> {
        self.states
            .iter()
            .filter(|state| state.active)
            .map(|state| ActiveGroup {
                index: state.index,
                progress: state.progress,
                elapsed_seconds: state.elapsed_seconds,
            })
            .collect()
    }

    /// Whether any group is active.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.states.iter().any(|state| state.active)
    }

    /// Advances time to `now_ms`, applying auto-stops and attach mirroring.
    /// Returns `true` when any group is active afterwards.
    pub fn tick(&mut self, now_ms: u64) -> bool {
        self.now_ms = now_ms;
        for state in &mut self.states {
            if state.active
                && state.attach_to.is_none()
                && let Some(deadline) = state.deadline_ms
                && now_ms >= deadline
            {
                state.deactivate();
            }
        }
        self.propagate_attach(now_ms);
        for state in &mut self.states {
            if state.active {
                state.recompute(now_ms);
            }
        }
        self.is_active()
    }

    /// Applies an animation event at `now_ms`.
    pub fn handle_event(&mut self, now_ms: u64, event: &Event) {
        self.tick(now_ms);
        for state in &mut self.states {
            let should_stop = state.active
                && state.attach_to.is_none()
                && matches!(
                    &state.animation.stop,
                    StopCondition::OnEvent(stop_event) if stop_event == event
                );
            if should_stop {
                state.deactivate();
            }
        }
        for state in &mut self.states {
            if state.attach_to.is_some() {
                continue;
            }
            let toggles = state.animation.toggle_events.contains(event);
            if toggles {
                if state.active {
                    state.deactivate();
                } else {
                    state.activate(now_ms);
                }
            }
            let starts = state.animation.start_events.contains(event);
            if starts {
                state.activate(now_ms);
            }
        }
        self.propagate_attach(now_ms);
        for state in &mut self.states {
            if state.active {
                state.recompute(now_ms);
            }
        }
    }

    /// Earliest millisecond timestamp at which the scheduler needs attention:
    /// an animation frame step, auto-stop deadline or reverse threshold.
    #[must_use]
    pub fn next_deadline_ms(&self) -> Option<u64> {
        let mut next: Option<u64> = None;
        let mut consider = |candidate: u64| {
            if candidate > self.now_ms {
                next = Some(match next {
                    Some(current) => current.min(candidate),
                    None => candidate,
                });
            }
        };
        for state in &self.states {
            if !state.active {
                continue;
            }
            if let Some(deadline) = state.deadline_ms {
                consider(deadline);
            }
            if let Some(duration) = state.duration_ms
                && duration > 0
            {
                let dur = u64::from(duration);
                let loops = state.animation.loops;
                let timeline_end = if loops > 0 {
                    Some(
                        state
                            .started_at_ms
                            .saturating_add(dur.saturating_mul(u64::from(loops))),
                    )
                } else {
                    None
                };
                if timeline_end.is_none_or(|end| self.now_ms < end) {
                    let step = u64::from(state.animation.step_ms.unwrap_or(1).max(1));
                    let elapsed = self.now_ms.saturating_sub(state.started_at_ms);
                    let next_step = state
                        .started_at_ms
                        .saturating_add((elapsed / step).saturating_add(1).saturating_mul(step));
                    consider(next_step);
                }
            }
            if let ReverseMode::AfterMs(ms) = state.animation.reverse {
                consider(state.started_at_ms.saturating_add(u64::from(ms)));
            }
        }
        next
    }

    fn propagate_attach(&mut self, now_ms: u64) {
        for index in 0..self.states.len() {
            let Some(prev_index) = self.states[index].attach_to else {
                continue;
            };
            let (prev_active, prev_started) = {
                let prev = &self.states[prev_index];
                (prev.active, prev.started_at_ms)
            };
            if prev_active {
                let needs_sync =
                    !self.states[index].active || self.states[index].started_at_ms != prev_started;
                if needs_sync {
                    self.states[index].active = true;
                    self.states[index].started_at_ms = prev_started;
                    self.states[index].deadline_ms = None;
                    self.states[index].recompute(now_ms);
                }
            } else if self.states[index].active {
                self.states[index].deactivate();
            }
        }
    }
}

#[cfg(test)]
mod tests;
