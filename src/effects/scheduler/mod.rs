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

mod active_group;
mod attach;
mod deadline;
mod events;
mod group_state;
mod lifecycle;
mod next_deadline;
mod progress;
mod schedule;

pub use active_group::ActiveGroup;
pub use group_state::GroupState;
pub use schedule::Scheduler;

#[cfg(test)]
mod tests;
