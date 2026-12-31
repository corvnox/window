// SPDX-License-Identifier: GPL-3.0-or-later

//! Export path resolution and file writing.

use std::path::{Path, PathBuf};

use crate::config::ExportConfig;

use super::text::sanitize_export;

/// Default export path under XDG state.
#[must_use]
pub fn default_export_path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_STATE_HOME").filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(dir).join("corvnox/scrollback.txt"));
    }
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(|home| PathBuf::from(home).join(".local/state/corvnox/scrollback.txt"))
}

/// Writes bounded sanitized export text to `path` (creating parents).
pub fn write_export(path: &Path, text: &str, config: &ExportConfig) -> Result<usize, String> {
    if !config.enabled {
        return Err("export disabled".to_owned());
    }
    let clean = sanitize_export(text, config.max_bytes);
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    std::fs::write(path, clean.as_bytes()).map_err(|error| error.to_string())?;
    Ok(clean.len())
}
