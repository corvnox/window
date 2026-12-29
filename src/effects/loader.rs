// SPDX-License-Identifier: GPL-3.0-or-later

//! Exteriorised pipeline/shader loading with strict bounds and warnings.
//!
//! Resolution order:
//!
//! 1. `config.shader_dir` when set, otherwise `$XDG_CONFIG_HOME/corvnox/shaders`
//!    or `$HOME/.config/corvnox/shaders`.
//! 2. Built-in embedded pipelines and shaders.
//!
//! A configured entry may be an absolute path to a `.pipeline` file (only when
//! `allow_user_shaders` is true). For relative names the loader accepts a
//! folder bundle first (`<dir>/<name>/<name>.pipeline`, shaders usually in that
//! same folder), then a legacy flat file (`<dir>/<name>.pipeline`), then falls
//! back to the built-in `x-trail` pipeline. Every shader referenced by a group
//! is resolved first next to the pipeline file, then in the shader directory,
//! then from the embedded built-ins.
//!
//! Files must be regular (symlinks are rejected), valid UTF-8 and at most
//! 256 KiB. At most 64 pipelines are loaded per call. Problems never abort the
//! whole load: the offending pipeline/shader is skipped and a warning is
//! recorded in [`LoadedEffects::warnings`].

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::config::{EffectsConfig, is_valid_shader_name};
use crate::effects::pipeline::{Pipeline, parse_pipeline};
use crate::effects::prelude::compose_shader;
use crate::effects::vars::substitute_vars;

/// Maximum pipeline entries processed per load call.
pub const MAX_LOADED_PIPELINES: usize = 64;
/// Maximum size of a pipeline or shader file in bytes.
pub const MAX_SHADER_FILE_BYTES: usize = 256 * 1024;
/// Maximum warnings retained in [`LoadedEffects::warnings`].
pub const MAX_LOAD_WARNINGS: usize = 512;

const BUILTIN_X_TRAIL_PIPELINE: &str = include_str!("builtins/x-trail/x-trail.pipeline");
const BUILTIN_X_TRAIL_WGSL: &str = include_str!("builtins/x-trail/x-lightning.wgsl");

/// Built-in pipeline table.
const BUILTIN_PIPELINES: &[(&str, &str)] = &[("x-trail", BUILTIN_X_TRAIL_PIPELINE)];

/// Built-in shader table. The built-in pipeline refers to `x-lightning`;
/// `x-trail` and `x_trail` are accepted aliases for the same WGSL source.
const BUILTIN_SHADERS: &[(&str, &str)] = &[
    ("x-lightning", BUILTIN_X_TRAIL_WGSL),
    ("x-trail", BUILTIN_X_TRAIL_WGSL),
    ("x_trail", BUILTIN_X_TRAIL_WGSL),
];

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
    /// Index into [`Pipeline::groups`].
    pub group_index: usize,
    /// Shaders that resolved successfully, in pipeline order.
    pub shaders: Vec<LoadedShader>,
}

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

/// Result of loading one [`EffectsConfig`], including non-fatal warnings.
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

/// Default user shader directory: `$XDG_CONFIG_HOME/corvnox/shaders` or
/// `$HOME/.config/corvnox/shaders`.
#[must_use]
pub fn default_shader_dir() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("corvnox").join("shaders"));
    }
    let home = std::env::var_os("HOME")?;
    if home.is_empty() {
        return None;
    }
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("corvnox")
            .join("shaders"),
    )
}

/// Loads built-in and external effect pipelines from a shader directory.
#[derive(Clone, Debug)]
pub struct EffectsLoader {
    shader_dir: Option<PathBuf>,
    allow_user_shaders: bool,
}

impl EffectsLoader {
    /// Creates a loader with an explicit directory and permission flag.
    #[must_use]
    pub fn new(shader_dir: Option<PathBuf>, allow_user_shaders: bool) -> Self {
        Self {
            shader_dir: if allow_user_shaders { shader_dir } else { None },
            allow_user_shaders,
        }
    }

    /// Creates a loader from configuration.
    #[must_use]
    pub fn from_config(config: &EffectsConfig) -> Self {
        if !config.allow_user_shaders {
            return Self::new(None, false);
        }
        let dir = config.shader_dir.clone().or_else(default_shader_dir);
        Self::new(dir, true)
    }

    /// Effective user shader directory, if user shaders are enabled.
    #[must_use]
    pub fn shader_dir(&self) -> Option<&Path> {
        if self.allow_user_shaders {
            self.shader_dir.as_deref()
        } else {
            None
        }
    }

    /// Loads the given pipeline names.
    #[must_use]
    pub fn load(&self, names: &[String]) -> LoadedEffects {
        let mut out = LoadedEffects::default();
        if names.len() > MAX_LOADED_PIPELINES {
            push_warning(
                &mut out.warnings,
                format!(
                    "effects: {} pipelines requested, loading only the first {MAX_LOADED_PIPELINES}",
                    names.len()
                ),
            );
        }
        for name in names.iter().take(MAX_LOADED_PIPELINES) {
            if out.pipelines.iter().any(|pipeline| &pipeline.name == name) {
                push_warning(
                    &mut out.warnings,
                    format!("effects: duplicate pipeline '{name}' ignored"),
                );
                continue;
            }
            if let Some(pipeline) = self.load_one(name, &mut out.warnings) {
                out.pipelines.push(pipeline);
            }
        }
        out
    }

    fn load_one(&self, name: &str, warnings: &mut Vec<String>) -> Option<LoadedPipeline> {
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

    fn resolve_pipeline(&self, name: &str) -> Result<ResolvedPipeline, String> {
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

    fn resolve_shader(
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

struct ResolvedPipeline {
    text: String,
    location: PipelineLocation,
}

impl ResolvedPipeline {
    fn label(&self) -> String {
        match &self.location {
            PipelineLocation::File(path) => path.display().to_string(),
            PipelineLocation::Builtin => "built-in".to_owned(),
        }
    }
}

fn push_warning(warnings: &mut Vec<String>, message: String) {
    if warnings.len() < MAX_LOAD_WARNINGS {
        warnings.push(message);
    }
}

fn read_regular_bounded(path: &Path) -> Result<String, String> {
    let metadata = std::fs::symlink_metadata(path)
        .map_err(|error| format!("cannot stat {}: {error}", path.display()))?;
    if !metadata.file_type().is_file() {
        return Err(format!("{} is not a regular file", path.display()));
    }
    if metadata.len() > MAX_SHADER_FILE_BYTES as u64 {
        return Err(format!(
            "{} is {} bytes, maximum is {MAX_SHADER_FILE_BYTES}",
            path.display(),
            metadata.len()
        ));
    }
    let bytes =
        std::fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    if bytes.len() > MAX_SHADER_FILE_BYTES {
        return Err(format!(
            "{} is {} bytes, maximum is {MAX_SHADER_FILE_BYTES}",
            path.display(),
            bytes.len()
        ));
    }
    String::from_utf8(bytes).map_err(|_| format!("{} is not valid UTF-8", path.display()))
}

/// Loads effects for `config`.
///
/// Returns an empty [`LoadedEffects`] without touching the filesystem when
/// effects are disabled or no shader pipeline is configured.
#[must_use]
pub fn load_effects(config: &EffectsConfig) -> LoadedEffects {
    if !config.enabled || config.shaders.is_empty() {
        return LoadedEffects::default();
    }
    EffectsLoader::from_config(config).load(&config.shaders)
}

#[cfg(test)]
mod tests;
