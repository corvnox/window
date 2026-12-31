// SPDX-License-Identifier: GPL-3.0-or-later

//! Hard parser limits.

/// Maximum groups accepted by a single pipeline.
pub const MAX_GROUPS: usize = 16;
/// Maximum shaders referenced by one group.
pub const MAX_SHADERS_PER_GROUP: usize = 8;
/// Maximum variables in the top-level scope or in one group.
pub const MAX_VARS_PER_SCOPE: usize = 64;
/// Maximum variables across the whole pipeline.
pub const MAX_VARS_TOTAL: usize = 256;
/// Maximum byte length of a `.pipeline` file.
pub const MAX_PIPELINE_BYTES: usize = 256 * 1024;
/// Maximum byte length of a single `.pipeline` line.
pub const MAX_LINE_BYTES: usize = 4096;
/// Maximum events listed in one `animation_start`/`animation_toggle` line.
pub const MAX_EVENTS_PER_DIRECTIVE: usize = 8;
/// Maximum animation timing value in milliseconds (24 hours).
pub const MAX_DURATION_MS: u32 = 86_400_000;
/// Maximum `animation_step` value in milliseconds.
pub const MAX_ANIMATION_STEP_MS: u32 = 1000;
/// Maximum finite loop count (`0` means loop forever).
pub const MAX_LOOPS: u32 = 1000;
/// Maximum steps accepted by `steps(n, ...)`.
pub const MAX_STEP_COUNT: u32 = 1000;
