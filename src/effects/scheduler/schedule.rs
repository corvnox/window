// SPDX-License-Identifier: GPL-3.0-or-later

//! Scheduler state, construction and state queries.

use crate::effects::pipeline::{MAX_ANIMATION_STEP_MS, Pipeline};

use super::active_group::ActiveGroup;
use super::group_state::GroupState;

/// Per-pipeline animation scheduler.
#[derive(Clone, Debug)]
pub struct Scheduler {
    pub(super) states: Vec<GroupState>,
    pub(super) now_ms: u64,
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
}
