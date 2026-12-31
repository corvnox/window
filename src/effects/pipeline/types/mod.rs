// SPDX-License-Identifier: GPL-3.0-or-later

//! Typed pipeline model: textures, events, animation curves and groups.

mod animation;
mod config;
mod curve;
mod document;
mod event;
mod group;
mod limits;
mod texture;

pub use animation::{ReverseMode, StepPosition, StopCondition};
pub use config::AnimationConfig;
pub use curve::Curve;
pub use document::Pipeline;
pub use event::{Event, MAX_USER_EVENT_LEN};
pub use group::Group;
pub use limits::{
    MAX_ANIMATION_STEP_MS, MAX_DURATION_MS, MAX_EVENTS_PER_DIRECTIVE, MAX_GROUPS, MAX_LINE_BYTES,
    MAX_LOOPS, MAX_PIPELINE_BYTES, MAX_SHADERS_PER_GROUP, MAX_STEP_COUNT, MAX_VARS_PER_SCOPE,
    MAX_VARS_TOTAL,
};
pub use texture::{OutputTexture, TextureName};
