// SPDX-License-Identifier: GPL-3.0-or-later

//! Embedded built-in pipeline and shader tables.

const BUILTIN_X_TRAIL_PIPELINE: &str = include_str!("../builtins/x-trail/x-trail.pipeline");
const BUILTIN_X_TRAIL_WGSL: &str = include_str!("../builtins/x-trail/x-lightning.wgsl");

/// Built-in pipeline table.
pub(super) const BUILTIN_PIPELINES: &[(&str, &str)] = &[("x-trail", BUILTIN_X_TRAIL_PIPELINE)];

/// Built-in shader table. The built-in pipeline refers to `x-lightning`;
/// `x-trail` and `x_trail` are accepted aliases for the same WGSL source.
pub(super) const BUILTIN_SHADERS: &[(&str, &str)] = &[
    ("x-lightning", BUILTIN_X_TRAIL_WGSL),
    ("x-trail", BUILTIN_X_TRAIL_WGSL),
    ("x_trail", BUILTIN_X_TRAIL_WGSL),
];
