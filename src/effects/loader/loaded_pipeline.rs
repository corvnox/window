// SPDX-License-Identifier: GPL-3.0-or-later

//! Loaded pipeline model.

use crate::effects::pipeline::Pipeline;

use super::loaded::LoadedGroup;
use super::locations::PipelineLocation;

/// A parsed pipeline with its resolved group shaders.
#[derive(Clone, Debug)]
pub struct LoadedPipeline {
    /// Configured pipeline name (or absolute path token).
    pub name: String,
    /// Where the pipeline document came from.
    pub location: PipelineLocation,
    /// Parsed pipeline model.
    pub pipeline: Pipeline,
    /// Resolved shaders aligned with `pipeline.groups`.
    pub groups: Vec<LoadedGroup>,
}

impl LoadedPipeline {
    /// Total number of resolved shaders across all groups.
    #[must_use]
    pub fn shader_count(&self) -> usize {
        self.groups.iter().map(|group| group.shaders.len()).sum()
    }
}
