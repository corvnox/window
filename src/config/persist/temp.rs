// SPDX-License-Identifier: GPL-3.0-or-later

//! Temporary file path generation and durable write/rename.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::ConfigError;

pub(super) fn temp_path(path: &Path) -> Result<PathBuf, ConfigError> {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return Err(ConfigError::new(format!(
            "invalid config path {}",
            path.display()
        )));
    };
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let temp_name = format!(".{name}.tmp-{}-{nanos}", std::process::id());
    Ok(path.with_file_name(temp_name))
}

pub(super) fn write_and_rename(temp: &Path, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = open_temp(temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(temp, path)
}

#[cfg(unix)]
fn open_temp(path: &Path) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;

    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
}

#[cfg(not(unix))]
fn open_temp(path: &Path) -> std::io::Result<std::fs::File> {
    OpenOptions::new().write(true).create_new(true).open(path)
}
