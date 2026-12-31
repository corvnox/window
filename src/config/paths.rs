// SPDX-License-Identifier: GPL-3.0-or-later

//! Configuration path discovery and file loading.

use std::path::{Path, PathBuf};

use super::{ConfigError, WindowConfig};

/// Default configuration path: `$XDG_CONFIG_HOME/corvnox/window.conf` or
/// `$HOME/.config/corvnox/window.conf`.
#[must_use]
pub fn default_path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(dir).join("corvnox/window.conf"));
    }
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(|home| PathBuf::from(home).join(".config/corvnox/window.conf"))
}

/// Loads a config path or defaults when the path is `None`/missing.
pub fn load(path: Option<&Path>) -> Result<WindowConfig, ConfigError> {
    let Some(path) = path else {
        return Ok(WindowConfig::default());
    };
    match std::fs::read_to_string(path) {
        Ok(text) => WindowConfig::parse(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(WindowConfig::default()),
        Err(error) => Err(ConfigError::new(format!(
            "cannot read {}: {error}",
            path.display()
        ))),
    }
}

/// Loads the default config file, or defaults when absent.
pub fn load_default() -> Result<WindowConfig, ConfigError> {
    load(default_path().as_deref())
}
