// SPDX-License-Identifier: GPL-3.0-or-later

//! Atomic TOML persistence for committed window settings.
//!
//! Writes a validated, round-tripped `window.conf` to a sibling temporary file
//! with user-only permissions (on Unix), syncs it and renames it over the
//! destination. Failed writes remove the temporary file and leave the previous
//! file untouched.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::{ConfigError, WindowConfig};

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

fn temp_path(path: &Path) -> Result<PathBuf, ConfigError> {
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

fn write_and_rename(temp: &Path, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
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

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(tag: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |duration| duration.as_nanos());
            let path = std::env::temp_dir().join(format!(
                "corvnox-window-persist-{tag}-{}-{nanos}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create temp dir");
            Self { path }
        }

        fn join(&self, name: &str) -> PathBuf {
            self.path.join(name)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn sample() -> WindowConfig {
        WindowConfig {
            title: "Saved".to_owned(),
            padding: 14,
            clipboard: crate::config::ClipboardConfig {
                osc52_write: true,
                osc52_read: false,
                copy_on_select: true,
                right_click_paste: true,
            },
            ..WindowConfig::default()
        }
    }

    #[test]
    fn saves_roundtrips_and_creates_parent_directories() {
        let dir = TempDir::new("create");
        let path = dir.join("nested/corvnox/window.conf");
        let config = sample();
        save_atomic(&path, &config).expect("save config");
        let text = fs::read_to_string(&path).expect("read saved config");
        let parsed = WindowConfig::parse(&text).expect("parse saved config");
        assert_eq!(parsed, config);
        let entries: Vec<_> = fs::read_dir(path.parent().expect("parent"))
            .expect("read parent")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
        assert_eq!(entries, vec![std::ffi::OsString::from("window.conf")]);
    }

    #[test]
    fn replaces_existing_file_without_leaving_temp_files() {
        let dir = TempDir::new("replace");
        let path = dir.join("window.conf");
        fs::write(&path, "title = \"Old\"\n").expect("seed config");
        let config = sample();
        save_atomic(&path, &config).expect("replace config");
        let parsed = WindowConfig::parse(&fs::read_to_string(&path).expect("read"))
            .expect("parse replaced config");
        assert_eq!(parsed.title, "Saved");
        assert_eq!(parsed.padding, 14);
        assert_eq!(parsed.clipboard, config.clipboard);
        assert_eq!(fs::read_dir(&dir.path).expect("read dir").count(), 1);
    }

    #[test]
    fn invalid_config_keeps_last_good_file_and_no_temp_file() {
        let dir = TempDir::new("invalid");
        let path = dir.join("window.conf");
        let original = "title = \"Last Good\"\n";
        fs::write(&path, original).expect("seed config");
        let bad = WindowConfig {
            cell_width: 0,
            ..WindowConfig::default()
        };
        let error = save_atomic(&path, &bad).expect_err("invalid config rejected");
        assert!(error.to_string().contains("cell_width"));
        assert_eq!(fs::read_to_string(&path).expect("read original"), original);
        assert_eq!(fs::read_dir(&dir.path).expect("read dir").count(), 1);
    }

    #[test]
    fn rename_failure_removes_temp_and_keeps_destination() {
        let dir = TempDir::new("failure");
        let destination = dir.join("window.conf");
        fs::create_dir(&destination).expect("create blocking directory");
        let error = save_atomic(&destination, &sample()).expect_err("directory target fails");
        assert!(error.to_string().contains("cannot write"));
        assert!(destination.is_dir());
        let entries: Vec<_> = fs::read_dir(&dir.path)
            .expect("read dir")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
        assert_eq!(entries, vec![std::ffi::OsString::from("window.conf")]);
    }

    #[test]
    fn parent_directory_failure_is_reported() {
        let dir = TempDir::new("parent");
        let blocker = dir.join("blocker");
        fs::write(&blocker, "not a directory").expect("write blocker");
        let path = blocker.join("window.conf");
        let error = save_atomic(&path, &sample()).expect_err("parent failure");
        assert!(error.to_string().contains("cannot create config directory"));
        assert_eq!(
            fs::read_to_string(&blocker).expect("blocker intact"),
            "not a directory"
        );
    }
}
