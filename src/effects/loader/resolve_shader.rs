// SPDX-License-Identifier: GPL-3.0-or-later

//! WGSL shader source resolution.

use super::builtins::BUILTIN_SHADERS;
use super::effects_loader::EffectsLoader;
use super::locations::{PipelineLocation, ShaderLocation};
use super::resolved::{ResolvedPipeline, read_regular_bounded};

impl EffectsLoader {
    pub(super) fn resolve_shader(
        &self,
        shader_name: &str,
        pipeline: &ResolvedPipeline,
    ) -> Result<(String, ShaderLocation), String> {
        let filename = format!("{shader_name}.wgsl");
        if let PipelineLocation::File(pipeline_path) = &pipeline.location
            && let Some(parent) = pipeline_path.parent()
        {
            let candidate = parent.join(&filename);
            match std::fs::symlink_metadata(&candidate) {
                Ok(_) => {
                    let text = read_regular_bounded(&candidate)?;
                    return Ok((text, ShaderLocation::NextToPipeline(candidate)));
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!("cannot stat {}: {error}", candidate.display()));
                }
            }
        }
        if let Some(dir) = self.shader_dir() {
            let candidate = dir.join(&filename);
            match std::fs::symlink_metadata(&candidate) {
                Ok(_) => {
                    let text = read_regular_bounded(&candidate)?;
                    return Ok((text, ShaderLocation::ShaderDir(candidate)));
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!("cannot stat {}: {error}", candidate.display()));
                }
            }
        }
        if let Some((_, text)) = BUILTIN_SHADERS
            .iter()
            .find(|(builtin_name, _)| *builtin_name == shader_name)
        {
            return Ok(((*text).to_owned(), ShaderLocation::Builtin));
        }
        Err(format!(
            "'{filename}' not found next to the pipeline, in the shader directory or in built-ins"
        ))
    }
}
