// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-group animation configuration.

use super::animation::{ReverseMode, StopCondition};
use super::curve::Curve;
use super::event::Event;

/// Per-group animation directives.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationConfig {
    /// Events that start (or restart) the group.
    pub start_events: Vec<Event>,
    /// Automatic stop condition.
    pub stop: StopCondition,
    /// Override for the scheduler frame step in milliseconds.
    pub step_ms: Option<u32>,
    /// Easing curve applied to progress.
    pub curve: Curve,
    /// Events that toggle the group on/off.
    pub toggle_events: Vec<Event>,
    /// Explicit duration in milliseconds.
    pub duration_ms: Option<u32>,
    /// Reverse playback mode.
    pub reverse: ReverseMode,
    /// Number of loops; `0` means loop forever.
    pub loops: u32,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            start_events: Vec::new(),
            stop: StopCondition::Never,
            step_ms: None,
            curve: Curve::Linear,
            toggle_events: Vec::new(),
            duration_ms: None,
            reverse: ReverseMode::No,
            loops: 1,
        }
    }
}
