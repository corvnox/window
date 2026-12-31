// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline and shader source locations.

use std::path::PathBuf;

/// Where a pipeline document was loaded from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PipelineLocation {
    /// External file on disk.
    File(PathBuf),
    /// Embedded built-in pipeline.
    Builtin,
}

/// Where a WGSL shader source was resolved from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShaderLocation {
    /// File next to the pipeline document.
    NextToPipeline(PathBuf),
    /// File in the configured shader directory.
    ShaderDir(PathBuf),
    /// Embedded built-in shader.
    Builtin,
}
