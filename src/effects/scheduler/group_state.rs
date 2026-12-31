// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-group animation state and construction.

use crate::effects::pipeline::{AnimationConfig, MAX_ANIMATION_STEP_MS, StopCondition};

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
    pub(super) animation: AnimationConfig,
    pub(super) attach_to: Option<usize>,
}

impl GroupState {
    pub(super) fn new(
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
}
