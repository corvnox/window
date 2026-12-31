// SPDX-License-Identifier: GPL-3.0-or-later

//! Loader result collection.

use super::loaded_pipeline::LoadedPipeline;

/// Result of loading one [`crate::config::EffectsConfig`], including non-fatal
/// warnings.
#[derive(Clone, Debug, Default)]
pub struct LoadedEffects {
    /// Successfully loaded pipelines in configuration order.
    pub pipelines: Vec<LoadedPipeline>,
    /// Warnings for skipped or partially loaded pipelines/shaders.
    pub warnings: Vec<String>,
}

impl LoadedEffects {
    /// Whether no pipeline loaded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pipelines.is_empty()
    }

    /// Total resolved shaders across all loaded pipelines.
    #[must_use]
    pub fn shader_count(&self) -> usize {
        self.pipelines
            .iter()
            .map(LoadedPipeline::shader_count)
            .sum()
    }
}
