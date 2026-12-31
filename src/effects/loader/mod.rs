// SPDX-License-Identifier: GPL-3.0-or-later

//! Exteriorised pipeline/shader loading with strict bounds and warnings.
//!
//! Resolution order:
//!
//! 1. `config.shader_dir` when set, otherwise `$XDG_CONFIG_HOME/corvnox/shaders`
//!    or `$HOME/.config/corvnox/shaders`.
//! 2. Built-in embedded pipelines and shaders.
//!
//! A configured entry may be an absolute path to a `.pipeline` file (only when
//! `allow_user_shaders` is true). For relative names the loader accepts a
//! folder bundle first (`<dir>/<name>/<name>.pipeline`, shaders usually in that
//! same folder), then a legacy flat file (`<dir>/<name>.pipeline`), then falls
//! back to the built-in `x-trail` pipeline. Every shader referenced by a group
//! is resolved first next to the pipeline file, then in the shader directory,
//! then from the embedded built-ins.
//!
//! Files must be regular (symlinks are rejected), valid UTF-8 and at most
//! 256 KiB. At most 64 pipelines are loaded per call. Problems never abort the
//! whole load: the offending pipeline/shader is skipped and a warning is
//! recorded in [`LoadedEffects::warnings`].

mod builtins;
mod default_dir;
mod effects_loader;
mod entry;
mod limits;
mod load;
mod load_one;
mod loaded;
mod loaded_effects;
mod loaded_pipeline;
mod locations;
mod resolve_pipeline;
mod resolve_shader;
mod resolved;

pub use default_dir::default_shader_dir;
pub use effects_loader::EffectsLoader;
pub use entry::load_effects;
pub use limits::{MAX_LOAD_WARNINGS, MAX_LOADED_PIPELINES, MAX_SHADER_FILE_BYTES};
pub use loaded::{LoadedGroup, LoadedShader};
pub use loaded_effects::LoadedEffects;
pub use loaded_pipeline::LoadedPipeline;
pub use locations::{PipelineLocation, ShaderLocation};

#[cfg(test)]
mod tests;
