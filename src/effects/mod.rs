// SPDX-License-Identifier: GPL-3.0-or-later

//! Exteriorisable post-processing shaders for the Corvnox window host.
//!
//! This module implements a bounded, kitty-compatible subset of a shader
//! pipeline language plus a WGSL post-processing runtime:
//!
//! * [`pipeline`] parses `.pipeline` documents into a typed [`Pipeline`] with
//!   readable [`EffectError`] diagnostics.
//! * [`vars`] parses typed variables and substitutes them into typed WGSL
//!   `const` declarations.
//! * [`loader`] resolves configured pipelines and their `.wgsl` shaders from a
//!   user directory or the embedded `x-trail` built-in, collecting warnings
//!   instead of failing the host.
//! * [`scheduler`] is a GPU-free animation state machine per group with
//!   events, auto-stop, toggle, attach, curves, reverse and loops.
//! * [`runtime`] owns wgpu offscreen textures (`a`, `b`, `persist`), compiles
//!   shaders with validation error scopes and encodes active groups into a
//!   caller-provided [`wgpu::CommandEncoder`].
//!
//! The runtime prepends [`prelude::PRELUDE`], which defines `FxData`, the
//! `fx` uniform, effect textures, sampler, fullscreen vertex entry point and
//! the `@fragment` wrapper calling the user shader entry point:
//!
//! ```wgsl
//! fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32>
//! ```
//!
//! Limits are enforced with typed [`EffectError`]s (16 groups, 8 shaders per
//! group, 64 vars per scope, 256 vars total, 256 KiB file, 4096-byte lines,
//! finite numbers). Typed `const NAME: <type> = <value>;` declarations are
//! replaced by matching pipeline `var` values (group scope wins over top
//! level).

mod error;

pub mod loader;
pub mod pipeline;
pub mod prelude;
pub mod runtime;
pub mod scheduler;
pub mod vars;

pub use error::EffectError;
pub use loader::{
    EffectsLoader, LoadedEffects, LoadedGroup, LoadedPipeline, LoadedShader, PipelineLocation,
    ShaderLocation, default_shader_dir, load_effects,
};
pub use pipeline::{
    AnimationConfig, Curve, Event, Event as EffectEvent, Group, MAX_ANIMATION_STEP_MS,
    MAX_DURATION_MS, MAX_EVENTS_PER_DIRECTIVE, MAX_GROUPS, MAX_LINE_BYTES, MAX_LOOPS,
    MAX_PIPELINE_BYTES, MAX_SHADERS_PER_GROUP, MAX_STEP_COUNT, MAX_USER_EVENT_LEN,
    MAX_VARS_PER_SCOPE, MAX_VARS_TOTAL, OutputTexture, Pipeline, ReverseMode, StepPosition,
    StopCondition, TextureName, parse_pipeline,
};
pub use prelude::{PRELUDE, compose_shader};
pub use runtime::{
    EffectChain, EffectFrame, EffectOutput, FX_DATA_BYTES, FX_DATA_SLOT_STRIDE, pack_fx_data,
    premultiply, srgb8_to_linear, unpremultiply,
};
pub use scheduler::{ActiveGroup, GroupState, Scheduler};
pub use vars::{
    SubstitutionResult, VarMap, VarType, VarValue, format_wgsl_f32, parse_var_value,
    substitute_vars,
};
