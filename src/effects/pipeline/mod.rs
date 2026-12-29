// SPDX-License-Identifier: GPL-3.0-or-later

//! `.pipeline` document model, parser and animation curves.
//!
//! The text format is a bounded subset of kitty's post-processing pipeline:
//!
//! ```text
//! # comments start with '#'
//! textures a b persist
//! var float BOLT_INTENSITY 0.75
//!
//! startgroup
//!     shaders x-lightning
//!     var float3 COLOR float3(0.75, 0.92, 1.0)
//!     animation_start cursor-trail-move|bell
//!     animation_stop 720
//!     animation_step 8
//!     animation_curve ease-out
//!     animation_toggle user:demo
//!     animation_duration 480
//!     animation_reverse no
//!     animation_loops 1
//!     attach
//!     output_texture default
//! endgroup
//! ```
//!
//! Limits (see the `MAX_*` constants): 16 groups, 8 shaders per group, 64
//! variables per scope, 256 variables total, 256 KiB file, 4096-byte lines,
//! finite numbers only and millisecond values bounded to 24 hours.

mod curve;
mod parse;
mod types;

pub use parse::parse_pipeline;
pub use types::{
    AnimationConfig, Curve, Event, Group, MAX_ANIMATION_STEP_MS, MAX_DURATION_MS,
    MAX_EVENTS_PER_DIRECTIVE, MAX_GROUPS, MAX_LINE_BYTES, MAX_LOOPS, MAX_PIPELINE_BYTES,
    MAX_SHADERS_PER_GROUP, MAX_STEP_COUNT, MAX_USER_EVENT_LEN, MAX_VARS_PER_SCOPE, MAX_VARS_TOTAL,
    OutputTexture, Pipeline, ReverseMode, StepPosition, StopCondition, TextureName,
};

#[cfg(test)]
mod tests;
