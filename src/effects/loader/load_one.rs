// SPDX-License-Identifier: GPL-3.0-or-later

//! Single pipeline parsing and shader resolution.

use std::collections::HashMap;

use crate::effects::pipeline::parse_pipeline;
use crate::effects::prelude::compose_shader;
use crate::effects::vars::substitute_vars;

use super::effects_loader::EffectsLoader;
use super::loaded::{LoadedGroup, LoadedShader};
use super::loaded_pipeline::LoadedPipeline;
use super::locations::ShaderLocation;
use super::resolved::push_warning;

impl EffectsLoader {
    pub(super) fn load_one(
        &self,
        name: &str,
        warnings: &mut Vec<String>,
    ) -> Option<LoadedPipeline> {
        let resolved = match self.resolve_pipeline(name) {
            Ok(resolved) => resolved,
            Err(message) => {
                push_warning(warnings, format!("effects: pipeline '{name}': {message}"));
                return None;
            }
        };
        let pipeline = match parse_pipeline(&resolved.text) {
            Ok(pipeline) => pipeline,
            Err(error) => {
                push_warning(
                    warnings,
                    format!(
                        "effects: pipeline '{}' ({}): {error}",
                        name,
                        resolved.label()
                    ),
                );
                return None;
            }
        };
        let mut groups = Vec::with_capacity(pipeline.groups.len());
        let mut shader_cache: HashMap<String, Result<(String, ShaderLocation), String>> =
            HashMap::new();
        for (group_index, group) in pipeline.groups.iter().enumerate() {
            let vars = pipeline.effective_vars(group_index);
            let mut loaded_shaders = Vec::with_capacity(group.shaders.len());
            for shader_name in &group.shaders {
                let resolved_shader = shader_cache
                    .entry(shader_name.clone())
                    .or_insert_with(|| self.resolve_shader(shader_name, &resolved));
                match resolved_shader {
                    Ok((raw_source, location)) => {
                        let substituted = substitute_vars(raw_source, &vars);
                        for warning in substituted.warnings {
                            push_warning(
                                warnings,
                                format!(
                                    "effects: pipeline '{name}' group {group_index}: {warning}"
                                ),
                            );
                        }
                        loaded_shaders.push(LoadedShader {
                            name: shader_name.clone(),
                            wgsl: compose_shader(&substituted.wgsl),
                            source: location.clone(),
                        });
                    }
                    Err(message) => push_warning(
                        warnings,
                        format!(
                            "effects: pipeline '{name}' group {group_index} shader '{shader_name}': {message}"
                        ),
                    ),
                }
            }
            groups.push(LoadedGroup {
                group_index,
                shaders: loaded_shaders,
            });
        }
        let resolved_shader_count: usize = groups.iter().map(|group| group.shaders.len()).sum();
        if resolved_shader_count == 0 {
            push_warning(
                warnings,
                format!("effects: pipeline '{name}' has no resolvable shaders and was skipped"),
            );
            return None;
        }
        Some(LoadedPipeline {
            name: name.to_owned(),
            location: resolved.location,
            pipeline,
            groups,
        })
    }
}
