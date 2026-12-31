// SPDX-License-Identifier: GPL-3.0-or-later

//! Atomic 0600 restore state load/save with corruption handling.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::RestoreConfig;

use super::model::RestoreState;
use super::sanitize::sanitize_state;

/// Maximum restore file bytes read or written.
pub const MAX_RESTORE_BYTES: usize = 512 * 1024;

/// Loads, parses and sanitizes restore state; missing/corrupt/oversize files
/// return `None` so startup treats them as no saved state.
#[must_use]
pub fn load_state(path: &Path, config: &RestoreConfig) -> Option<RestoreState> {
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > MAX_RESTORE_BYTES as u64 {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    let state: RestoreState = toml::from_str(&text).ok()?;
    sanitize_state(state, config)
}

/// Saves sanitized state atomically with mode 0600 and fsync.
pub fn save_state(path: &Path, state: &RestoreState, config: &RestoreConfig) -> Result<(), String> {
    let state = sanitize_state(state.clone(), config).ok_or_else(|| "invalid state".to_owned())?;
    let text = toml::to_string(&state).map_err(|error| error.to_string())?;
    if text.len() > MAX_RESTORE_BYTES {
        return Err("state exceeds size limit".to_owned());
    }
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let temp = temp_path(path)?;
    let result = write_temp(&temp, path, text.as_bytes());
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result.map_err(|error| error.to_string())
}

fn temp_path(path: &Path) -> Result<PathBuf, String> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "invalid state path".to_owned())?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    Ok(path.with_file_name(format!(".{name}.tmp-{}-{nanos}", std::process::id())))
}

fn write_temp(temp: &Path, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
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
