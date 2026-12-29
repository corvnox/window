// SPDX-License-Identifier: GPL-3.0-or-later

//! Exteriorisable post-processing shaders for the Corvnox window host.
//!
//! This module implements a bounded, kitty-compatible subset of a shader
//! pipeline language plus a WGSL post-processing runtime:
//!
//! * [`pipeline`] parses `.pipeline` documents (`textures`, `var`,
//!   `startgroup`/`endgroup`, `shaders`, animation directives, `attach` and
//!   `output_texture`) into a typed [`Pipeline`] with readable
//!   [`EffectError`] diagnostics.
//! * [`vars`] parses typed variables (`float`, `int`, `uint`, `bool`,
//!   `float2/3/4`, `vec2/3/4`) and substitutes them into typed WGSL `const`
//!   declarations (`const NAME: f32 = ...;` and `i32`/`u32`/`bool`/vectors).
//! * [`loader`] resolves configured pipelines and their `.wgsl` shaders from a
//!   user directory or the embedded `x-trail` built-in, collecting warnings
//!   instead of failing the host.
//! * [`scheduler`] is a GPU-free animation state machine per group with
//!   events, auto-stop, toggle, attach, curves, reverse and loops.
//! * [`runtime`] owns wgpu offscreen textures (`a`, `b`, `persist`), compiles
//!   shaders with validation error scopes and encodes active groups into a
//!   caller-provided [`wgpu::CommandEncoder`].
//!
//! # Pipeline format
//!
//! Comments start with `#`; blank lines are ignored. Top-level directives are
//! `textures a b persist` and `var <type> <name> <value>`. Groups are delimited
//! by `startgroup`/`endgroup` and accept:
//!
//! ```text
//! shaders <name>...                     # 1..=8 shader names
//! var <type> <name> <value>             # overrides top-level vars
//! animation_start <event>[|<event>...]
//! animation_stop <ms>|<event>|never
//! animation_step <ms>                   # 1..=1000
//! animation_curve <curve>
//! animation_toggle <event>[|<event>...]
//! animation_duration <ms>               # 1..=86400000
//! animation_reverse yes|no|<ms>
//! animation_loops <n>                   # 0 loops forever, 1..=1000
//! attach                                # mirror the previous group
//! output_texture default|a|b|persist
//! ```
//!
//! Events are `cursor-trail-move`, `bell`, `focus-in`, `focus-out` and
//! `user:<name>`. Curves are `linear`, `ease`, `ease-in`, `ease-out`,
//! `ease-in-out`, `step-start`, `step-end`, `cubic-bezier(x1,y1,x2,y2)` and
//! `steps(n[, start|end|jump-start|jump-end])`. Limits are enforced with
//! typed [`EffectError`]s (16 groups, 8 shaders per group, 64 vars per scope,
//! 256 vars total, 256 KiB file, 4096-byte lines, finite numbers).
//!
//! # WGSL contract
//!
//! The runtime prepends [`prelude::PRELUDE`], which defines `FxData`, the
//! `fx` uniform, `fx_backbuffer`, `fx_a`, `fx_b`, `fx_persist`, `fx_sampler`,
//! the fullscreen vertex entry point and the `@fragment` wrapper. The user
//! shader must define:
//!
//! ```wgsl
//! fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32>
//! ```
//!
//! `color` is the chain input sampled at `uv`; `pos` is in pixels; `uv` is in
//! `0..1` with a top-left origin. `fx` exposes `viewport_size_pixels`,
//! `timestamp`, `animation_progress`, `animation_elapsed`, `cursor_color`,
//! `cursor_trail_color`, `mouse_pos`, `cursor_trail_edge`,
//! `cursor_trail_prev_edge` and `cursor_trail_change_time`. The helper
//! functions `fx_sample_backbuffer`, `fx_sample_a`, `fx_sample_b` and
//! `fx_sample_persist` sample the bound textures with clamped coordinates.
//! Typed `const NAME: <type> = <value>;` declarations are replaced by matching
//! pipeline `var` values (group scope wins over top level).
//!
//! # Integration sketch
//!
//! ```no_run
//! # use window::effects::{EffectChain, EffectFrame, EffectEvent, load_effects};
//! # use window::config::EffectsConfig;
//! # fn demo(
//! #     device: &wgpu::Device,
//! #     queue: &wgpu::Queue,
//! #     encoder: &mut wgpu::CommandEncoder,
//! #     scene: &wgpu::TextureView,
//! #     format: wgpu::TextureFormat,
//! # ) {
//! let config = EffectsConfig::default();
//! let loaded = load_effects(&config);
//! let mut chain = EffectChain::new(device, queue, format, 1280, 720, &loaded);
//! chain.handle_event(1000, &EffectEvent::CursorTrailMove);
//! let frame = EffectFrame::new(1000);
//! let output = chain.process(encoder, scene, &frame);
//! let view_to_present = output.view();
//! let _next = chain.next_deadline_ms();
//! # }
//! ```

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
    AnimationConfig, Curve, Event, Group, MAX_ANIMATION_STEP_MS, MAX_DURATION_MS,
    MAX_EVENTS_PER_DIRECTIVE, MAX_GROUPS, MAX_LINE_BYTES, MAX_LOOPS, MAX_PIPELINE_BYTES,
    MAX_SHADERS_PER_GROUP, MAX_STEP_COUNT, MAX_USER_EVENT_LEN, MAX_VARS_PER_SCOPE, MAX_VARS_TOTAL,
    OutputTexture, Pipeline, ReverseMode, StepPosition, StopCondition, TextureName, parse_pipeline,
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

/// Alias for the animation event type used by the chain API.
pub type EffectEvent = Event;
