// SPDX-License-Identifier: GPL-3.0-or-later

//! Loader limits.

/// Maximum pipeline entries processed per load call.
pub const MAX_LOADED_PIPELINES: usize = 64;
/// Maximum size of a pipeline or shader file in bytes.
pub const MAX_SHADER_FILE_BYTES: usize = 256 * 1024;
/// Maximum warnings retained in [`crate::effects::loader::LoadedEffects::warnings`].
pub const MAX_LOAD_WARNINGS: usize = 512;
