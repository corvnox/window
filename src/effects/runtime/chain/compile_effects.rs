// SPDX-License-Identifier: GPL-3.0-or-later

//! Shader pipeline compilation for all loaded effects.

use crate::effects::loader::LoadedEffects;
use crate::effects::runtime::compile::compile_pipeline;
use crate::effects::scheduler::Scheduler;

use super::compiled::{CompiledGroup, CompiledPipeline, CompiledShader};

pub(super) struct CompiledEffects {
    pub(super) pipelines: Vec<CompiledPipeline>,
    pub(super) warnings: Vec<String>,
    pub(super) max_passes: usize,
}

pub(super) fn compile_loaded_effects(
    device: &wgpu::Device,
    pipeline_layout: &wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
    effects: &LoadedEffects,
    default_step_ms: u32,
) -> CompiledEffects {
    let mut warnings = Vec::new();
    let mut pipelines = Vec::new();
    let mut max_passes = 0_usize;
    for loaded in &effects.pipelines {
        let scheduler = Scheduler::new(&loaded.pipeline, default_step_ms);
        let mut groups = Vec::with_capacity(loaded.pipeline.groups.len());
        let mut runnable_shaders = 0_usize;
        for (group_index, group) in loaded.pipeline.groups.iter().enumerate() {
            let mut shaders = Vec::new();
            if let Some(loaded_group) = loaded
                .groups
                .iter()
                .find(|candidate| candidate.group_index == group_index)
            {
                for loaded_shader in &loaded_group.shaders {
                    let label = format!(
                        "corvnox effects {}/group{group_index}/{}",
                        loaded.name, loaded_shader.name
                    );
                    match compile_pipeline(
                        device,
                        pipeline_layout,
                        format,
                        &label,
                        &loaded_shader.wgsl,
                    ) {
                        Ok(pipeline) => shaders.push(CompiledShader { pipeline }),
                        Err(message) => warnings.push(format!(
                            "effects: shader '{}' in pipeline '{}' group {group_index} skipped: {message}",
                            loaded_shader.name, loaded.name
                        )),
                    }
                }
            }
            runnable_shaders += shaders.len();
            groups.push(CompiledGroup {
                output_texture: group.output_texture,
                shaders,
            });
        }
        if runnable_shaders > 0 {
            max_passes = max_passes.saturating_add(runnable_shaders);
            pipelines.push(CompiledPipeline {
                name: loaded.name.clone(),
                groups,
                scheduler,
            });
        } else if loaded
            .pipeline
            .groups
            .iter()
            .any(|group| !group.shaders.is_empty())
        {
            warnings.push(format!(
                "effects: pipeline '{}' has no runnable shaders and was skipped",
                loaded.name
            ));
        }
    }
    CompiledEffects {
        pipelines,
        warnings,
        max_passes,
    }
}
