// SPDX-License-Identifier: GPL-3.0-or-later

//! Printable path and helper text validation.

use super::super::super::schema::WindowConfig;
use crate::config::ConfigError;

use super::profiles;

pub(super) fn printable(
    name: &str,
    value: &str,
    min: usize,
    max: usize,
) -> Result<(), ConfigError> {
    let len = value.chars().count();
    if len < min || len > max || value.chars().any(char::is_control) {
        return Err(ConfigError::new(format!(
            "{name} must be {min}..={max} printable chars"
        )));
    }
    Ok(())
}

pub(super) fn validate(config: &WindowConfig) -> Result<(), ConfigError> {
    let shell = &config.shell_integration;
    if let Some(dir) = &shell.shell_dir {
        printable("shell_integration.shell_dir", dir, 1, 512)?;
    }
    if let Some(dir) = &shell.terminfo_dir {
        printable("shell_integration.terminfo_dir", dir, 1, 512)?;
    }
    if let Some(path) = &config.export.path {
        printable("export.path", path, 1, 512)?;
    }
    printable("ssh_panel.helper", &config.ssh_panel.helper, 1, 256)?;
    profiles::validate(&config.profiles)?;
    Ok(())
}
