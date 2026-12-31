// SPDX-License-Identifier: GPL-3.0-or-later

//! Stop, reverse and step easing controls.

use super::event::Event;

/// When an active group stops by itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum StopCondition {
    /// Deactivate after the given milliseconds.
    AfterMs(u32),
    /// Deactivate when the given event arrives.
    OnEvent(Event),
    /// Never stop automatically.
    #[default]
    Never,
}

/// Reverse playback configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReverseMode {
    /// Play forward.
    #[default]
    No,
    /// Mirror progress for the whole animation.
    Yes,
    /// Play forward until the given milliseconds, then mirror.
    AfterMs(u32),
}

/// Step easing position for `steps(n, ...)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepPosition {
    /// Jump at the start of each interval (`start`/`jump-start`).
    JumpStart,
    /// Jump at the end of each interval (`end`/`jump-end`).
    JumpEnd,
}
