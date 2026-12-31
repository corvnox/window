// SPDX-License-Identifier: GPL-3.0-or-later

//! Argument parsing and config path validation.

use std::path::PathBuf;

use crate::error::WindowError;

use super::options::CliOptions;

/// Maximum accepted `--config` path length in bytes.
pub(super) const MAX_CONFIG_PATH_BYTES: usize = 4096;

impl CliOptions {
    /// Parses process arguments (without argv[0]).
    pub fn parse(args: &[String]) -> Result<Self, WindowError> {
        let mut options = Self::default();
        let mut iter = args.iter();
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--smoke" => options.smoke = true,
                "--detached-tab" => options.detached_tab = true,
                "--config" => {
                    let value = iter
                        .next()
                        .ok_or_else(|| WindowError::Usage("--config requires a path".to_owned()))?;
                    set_config_path(&mut options, value)?;
                }
                "--help" | "-h" => options.help = true,
                "--version" | "-V" => options.version = true,
                other => {
                    if let Some(value) = other.strip_prefix("--config=") {
                        set_config_path(&mut options, value)?;
                    } else {
                        return Err(WindowError::Usage(format!("unknown argument {other:?}")));
                    }
                }
            }
        }
        Ok(options)
    }
}

fn set_config_path(options: &mut CliOptions, value: &str) -> Result<(), WindowError> {
    if value.is_empty() {
        return Err(WindowError::Usage(
            "--config requires a non-empty path".to_owned(),
        ));
    }
    if value.len() > MAX_CONFIG_PATH_BYTES {
        return Err(WindowError::Usage(format!(
            "--config path exceeds {MAX_CONFIG_PATH_BYTES} bytes"
        )));
    }
    if value.chars().any(char::is_control) {
        return Err(WindowError::Usage(
            "--config path must not contain control characters".to_owned(),
        ));
    }
    options.config = Some(PathBuf::from(value));
    Ok(())
}
