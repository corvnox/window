// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolved shader and group models.

use super::locations::ShaderLocation;

/// One shader resolved, substituted and composed with the WGSL prelude.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedShader {
    /// Shader name as written in the pipeline.
    pub name: String,
    /// Final WGSL source (prelude + substituted user code).
    pub wgsl: String,
    /// Where the source came from.
    pub source: ShaderLocation,
}

/// Resolved shaders for one pipeline group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedGroup {
    /// Index into [`crate::effects::pipeline::Pipeline::groups`].
    pub group_index: usize,
    /// Shaders that resolved successfully, in pipeline order.
    pub shaders: Vec<LoadedShader>,
}
