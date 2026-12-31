// SPDX-License-Identifier: GPL-3.0-or-later

//! Validated atomic save entry point.

use std::path::Path;

use super::temp::{temp_path, write_and_rename};
use crate::config::{ConfigError, WindowConfig};

/// Upper bound for a serialized configuration write (256 KiB).
const MAX_CONFIG_WRITE_BYTES: usize = 256 * 1024;

/// Serializes and atomically replaces `path` with `config`.
///
/// The config is validated and round-tripped before any filesystem write.
/// Missing parent directories are created. On any failure the temporary file is
/// removed and an existing destination is left untouched.
pub fn save_atomic(path: &Path, config: &WindowConfig) -> Result<(), ConfigError> {
    config.validate()?;
    let text = toml::to_string(config)
        .map_err(|error| ConfigError::new(format!("cannot serialize config: {error}")))?;
    if text.len() > MAX_CONFIG_WRITE_BYTES {
        return Err(ConfigError::new(format!(
            "serialized config is {} bytes, limit is {MAX_CONFIG_WRITE_BYTES} bytes",
            text.len()
        )));
    }
    WindowConfig::parse(&text)
        .map_err(|error| ConfigError::new(format!("serialized config is invalid: {error}")))?;
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|error| {
            ConfigError::new(format!(
                "cannot create config directory {}: {error}",
                parent.display()
            ))
        })?;
    }
    let temp = temp_path(path)?;
    let result = write_and_rename(&temp, path, text.as_bytes());
    if let Err(error) = result {
        let _ = std::fs::remove_file(&temp);
        return Err(ConfigError::new(format!(
            "cannot write {}: {error}",
            path.display()
        )));
    }
    Ok(())
}
