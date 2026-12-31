// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline document resolution.

use std::path::Path;

use crate::config::is_valid_shader_name;

use super::builtins::BUILTIN_PIPELINES;
use super::effects_loader::EffectsLoader;
use super::locations::PipelineLocation;
use super::resolved::{ResolvedPipeline, read_regular_bounded};

impl EffectsLoader {
    pub(super) fn resolve_pipeline(&self, name: &str) -> Result<ResolvedPipeline, String> {
        let path = Path::new(name);
        if path.is_absolute() {
            if !self.allow_user_shaders {
                return Err("absolute pipeline paths require allow_user_shaders = true".to_owned());
            }
            let text = read_regular_bounded(path)?;
            return Ok(ResolvedPipeline {
                text,
                location: PipelineLocation::File(path.to_path_buf()),
            });
        }
        if !is_valid_shader_name(name) {
            return Err(
                "pipeline name must be a single path-free token of ASCII letters, digits, '.', '_' or '-'"
                    .to_owned(),
            );
        }
        if let Some(dir) = self.shader_dir() {
            let bundle = dir.join(name);
            match std::fs::symlink_metadata(&bundle) {
                Ok(metadata) => {
                    if metadata.file_type().is_symlink() {
                        return Err(format!("{} is a symlink", bundle.display()));
                    }
                    if !metadata.is_dir() {
                        return Err(format!("{} is not a directory", bundle.display()));
                    }
                    let candidate = bundle.join(format!("{name}.pipeline"));
                    let text = read_regular_bounded(&candidate)
                        .map_err(|message| format!("bundle {}: {message}", bundle.display()))?;
                    return Ok(ResolvedPipeline {
                        text,
                        location: PipelineLocation::File(candidate),
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!("cannot stat {}: {error}", bundle.display()));
                }
            }
            let candidate = dir.join(format!("{name}.pipeline"));
            match std::fs::symlink_metadata(&candidate) {
                Ok(_) => {
                    let text = read_regular_bounded(&candidate)?;
                    return Ok(ResolvedPipeline {
                        text,
                        location: PipelineLocation::File(candidate),
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!("cannot stat {}: {error}", candidate.display()));
                }
            }
        }
        if let Some((_, text)) = BUILTIN_PIPELINES
            .iter()
            .find(|(builtin_name, _)| *builtin_name == name)
        {
            return Ok(ResolvedPipeline {
                text: (*text).to_owned(),
                location: PipelineLocation::Builtin,
            });
        }
        if self.allow_user_shaders {
            Err(match self.shader_dir() {
                Some(dir) => format!(
                    "'{name}.pipeline' not found in {} or in built-ins",
                    dir.display()
                ),
                None => format!("'{name}.pipeline' not found in built-ins (no shader directory)"),
            })
        } else {
            Err(format!(
                "'{name}.pipeline' not found in built-ins (user shaders disabled)"
            ))
        }
    }
}
