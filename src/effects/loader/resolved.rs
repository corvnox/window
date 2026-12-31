// SPDX-License-Identifier: GPL-3.0-or-later

//! Internal resolved-pipeline state and file helpers.

use std::path::Path;

use super::limits::{MAX_LOAD_WARNINGS, MAX_SHADER_FILE_BYTES};
use super::locations::PipelineLocation;

pub(super) struct ResolvedPipeline {
    pub(super) text: String,
    pub(super) location: PipelineLocation,
}

impl ResolvedPipeline {
    pub(super) fn label(&self) -> String {
        match &self.location {
            PipelineLocation::File(path) => path.display().to_string(),
            PipelineLocation::Builtin => "built-in".to_owned(),
        }
    }
}

pub(super) fn push_warning(warnings: &mut Vec<String>, message: String) {
    if warnings.len() < MAX_LOAD_WARNINGS {
        warnings.push(message);
    }
}

pub(super) fn read_regular_bounded(path: &Path) -> Result<String, String> {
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
