// SPDX-License-Identifier: GPL-3.0-or-later

//! Polling helper for TOML configuration live reload.
//!
//! [`ConfigWatcher`] remembers the metadata fingerprint (existence,
//! modification time and size) of the last configuration it loaded. Each
//! [`ConfigWatcher::poll`] returns:
//!
//! - [`ReloadResult::Unchanged`] when the observed state matches the last
//!   successful poll;
//! - [`ReloadResult::Reloaded`] with the parsed [`WindowConfig`] when a file
//!   appeared, changed or was deleted;
//! - [`ReloadResult::Error`] when an existing file cannot be read or parsed.
//!
//! Missing files and watchers without a path are not errors: they resolve to
//! [`WindowConfig::default`]. On error the watcher keeps the previous
//! fingerprint and never stores a broken config, so callers should keep their
//! last good [`WindowConfig`] and poll again later.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::{ConfigError, WindowConfig, default_path};

/// Result of [`ConfigWatcher::poll`].
///
/// `Reloaded` carries the complete config by value so callers can swap their
/// active config directly; the size difference between variants is intentional.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum ReloadResult {
    /// The watched state did not change since the previous poll.
    Unchanged,
    /// A new configuration was loaded, or defaults were restored because the
    /// file is missing.
    Reloaded(WindowConfig),
    /// The file could not be read or parsed. The watcher keeps its last
    /// successful fingerprint; callers keep their last good config.
    Error(ConfigError),
}

impl ReloadResult {
    /// Whether the poll reported no change.
    #[must_use]
    pub const fn is_unchanged(&self) -> bool {
        matches!(self, Self::Unchanged)
    }

    /// Returns the loaded config when the result is [`Self::Reloaded`].
    #[must_use]
    pub const fn config(&self) -> Option<&WindowConfig> {
        match self {
            Self::Reloaded(config) => Some(config),
            Self::Unchanged | Self::Error(_) => None,
        }
    }

    /// Returns the configuration error when the result is [`Self::Error`].
    #[must_use]
    pub const fn error(&self) -> Option<&ConfigError> {
        match self {
            Self::Error(error) => Some(error),
            Self::Unchanged | Self::Reloaded(_) => None,
        }
    }

    /// Consumes the result and returns the loaded config, if any.
    #[must_use]
    pub fn into_config(self) -> Option<WindowConfig> {
        match self {
            Self::Reloaded(config) => Some(config),
            Self::Unchanged | Self::Error(_) => None,
        }
    }
}

/// Outcome of polling a [`ConfigReloader`].
///
/// `Applied` carries the complete config by value so callers can swap their
/// active config directly; the size difference between variants is intentional.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum ReloadEvent {
    /// The watched state did not change since the previous poll.
    Unchanged,
    /// A new valid configuration was loaded and became the current config.
    Applied(WindowConfig),
    /// The file failed to reload; the previous good config stays current.
    /// `first_report` is true once per distinct error message so callers can
    /// log the failure without spamming.
    Error {
        /// Human-readable configuration error.
        message: String,
        /// Whether this is the first poll that reported this message.
        first_report: bool,
    },
}

/// Watcher wrapper that keeps the last good config across reload errors.
///
/// Poll it from the event loop. `Reloaded` results replace the current config
/// and clear any recorded error; `Error` results leave the current config
/// untouched and report whether the error message is new.
#[derive(Clone, Debug)]
pub struct ConfigReloader {
    watcher: ConfigWatcher,
    current: WindowConfig,
    reported_error: Option<String>,
}

impl ConfigReloader {
    /// Wraps `watcher` with `initial` as the current good configuration.
    #[must_use]
    pub fn new(watcher: ConfigWatcher, initial: WindowConfig) -> Self {
        Self {
            watcher,
            current: initial,
            reported_error: None,
        }
    }

    /// Last good configuration; never replaced by a failed reload.
    #[must_use]
    pub fn current(&self) -> &WindowConfig {
        &self.current
    }

    /// Underlying polling watcher.
    #[must_use]
    pub fn watcher(&self) -> &ConfigWatcher {
        &self.watcher
    }

    /// Most recent error message that has not yet been superseded by a
    /// successful reload, if any.
    #[must_use]
    pub fn last_error(&self) -> Option<&str> {
        self.reported_error.as_deref()
    }

    /// Polls the watcher once and updates the last good configuration.
    pub fn poll(&mut self) -> ReloadEvent {
        match self.watcher.poll() {
            ReloadResult::Unchanged => ReloadEvent::Unchanged,
            ReloadResult::Reloaded(config) => {
                self.current = config.clone();
                self.reported_error = None;
                ReloadEvent::Applied(config)
            }
            ReloadResult::Error(error) => {
                let message = error.to_string();
                let first_report = self.reported_error.as_deref() != Some(message.as_str());
                self.reported_error = Some(message.clone());
                ReloadEvent::Error {
                    message,
                    first_report,
                }
            }
        }
    }
}

/// Polling watcher for the window configuration file.
///
/// The watcher is a plain state machine with no background thread or OS
/// notification dependency. Poll it from the event loop or a timer. The first
/// poll always reports `Reloaded` or `Error`; later polls compare file
/// existence, modification time and length before re-reading the file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConfigWatcher {
    path: Option<PathBuf>,
    last_modified: Option<SystemTime>,
    last_len: Option<u64>,
    // `None` before the first poll, `Some(false)` for a missing file and
    // `Some(true)` for a loaded file. Lets missing -> missing be `Unchanged`
    // while the first missing poll still returns defaults.
    last_exists: Option<bool>,
}

impl ConfigWatcher {
    /// Creates a watcher with no path; every poll resolves to defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a watcher for [`crate::config::default_path`], if one exists.
    #[must_use]
    pub fn from_default() -> Self {
        Self {
            path: default_path(),
            ..Self::default()
        }
    }

    /// Creates a watcher for an explicit path.
    #[must_use]
    pub fn new_at(path: impl Into<PathBuf>) -> Self {
        Self {
            path: Some(path.into()),
            ..Self::default()
        }
    }

    /// Watched path, if any.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Modification time of the last successfully loaded file, if any.
    #[must_use]
    pub fn last_modified(&self) -> Option<SystemTime> {
        self.last_modified
    }

    /// Length in bytes of the last successfully loaded file, if any.
    #[must_use]
    pub const fn last_len(&self) -> Option<u64> {
        self.last_len
    }

    /// Polls the watched path for changes.
    ///
    /// The first poll always returns a result: `Reloaded` with the parsed
    /// config, defaults when the path is absent or `None`, or `Error` when an
    /// existing file is unreadable or invalid. Subsequent polls return
    /// `Unchanged` when existence, modification time and length match the last
    /// successful state. Deleting the file counts as a change and yields
    /// defaults; recreating it loads it again. Errors never advance the
    /// fingerprint, so the caller's last good config stays valid and the watcher
    /// retries until the file becomes readable and valid.
    pub fn poll(&mut self) -> ReloadResult {
        let Some(path) = self.path.clone() else {
            return self.poll_missing();
        };
        let metadata = match std::fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return self.poll_missing();
            }
            Err(error) => {
                return ReloadResult::Error(ConfigError::new(format!(
                    "cannot read metadata for {}: {error}",
                    path.display()
                )));
            }
        };
        let modified = metadata.modified().ok();
        let len = metadata.len();
        if self.last_exists == Some(true)
            && self.last_modified == modified
            && self.last_len == Some(len)
        {
            return ReloadResult::Unchanged;
        }
        match std::fs::read_to_string(&path) {
            Ok(text) => match WindowConfig::parse(&text) {
                Ok(config) => {
                    self.last_exists = Some(true);
                    self.last_modified = modified;
                    self.last_len = Some(len);
                    ReloadResult::Reloaded(config)
                }
                Err(error) => ReloadResult::Error(error),
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => self.poll_missing(),
            Err(error) => ReloadResult::Error(ConfigError::new(format!(
                "cannot read {}: {error}",
                path.display()
            ))),
        }
    }

    fn poll_missing(&mut self) -> ReloadResult {
        if self.last_exists == Some(false) {
            return ReloadResult::Unchanged;
        }
        self.last_exists = Some(false);
        self.last_modified = None;
        self.last_len = None;
        ReloadResult::Reloaded(WindowConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::time::SystemTime;

    use super::*;

    struct TempFile {
        path: PathBuf,
    }

    impl TempFile {
        fn new(tag: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_or(0, |duration| duration.as_nanos());
            let path = std::env::temp_dir().join(format!(
                "corvnox-window-reload-{tag}-{}-{nanos}.conf",
                std::process::id()
            ));
            let _ = fs::remove_file(&path);
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }

        fn write(&self, contents: &str) {
            fs::write(&self.path, contents).expect("write temp config");
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.path);
        }
    }

    fn expect_reloaded(watcher: &mut ConfigWatcher) -> WindowConfig {
        match watcher.poll() {
            ReloadResult::Reloaded(config) => config,
            other => panic!("expected Reloaded, got {other:?}"),
        }
    }

    #[test]
    fn watcher_without_path_uses_defaults() {
        let mut watcher = ConfigWatcher::new();
        assert_eq!(watcher, ConfigWatcher::default());
        assert_eq!(watcher.path(), None);
        assert_eq!(watcher.last_modified(), None);
        assert_eq!(watcher.last_len(), None);
        match watcher.poll() {
            ReloadResult::Reloaded(config) => assert_eq!(config, WindowConfig::default()),
            other => panic!("expected defaults, got {other:?}"),
        }
        assert!(watcher.poll().is_unchanged());
        assert!(watcher.poll().config().is_none());
        assert!(watcher.poll().error().is_none());
    }

    #[test]
    fn missing_file_reloads_defaults_once_then_unchanged() {
        let file = TempFile::new("missing");
        let mut watcher = ConfigWatcher::new_at(file.path());
        assert_eq!(watcher.path(), Some(file.path()));
        assert_eq!(watcher.last_len(), None);

        match watcher.poll() {
            ReloadResult::Reloaded(config) => assert_eq!(config, WindowConfig::default()),
            other => panic!("expected defaults, got {other:?}"),
        }
        assert_eq!(watcher.last_modified(), None);
        assert_eq!(watcher.last_len(), None);
        assert!(watcher.poll().is_unchanged());

        // Creating the file is observed as a change.
        file.write("title = \"Created\"\n");
        let created = expect_reloaded(&mut watcher);
        assert_eq!(created.title, "Created");
        assert_eq!(
            watcher.last_len(),
            Some(fs::metadata(file.path()).expect("meta").len())
        );
        assert!(watcher.poll().is_unchanged());
    }

    #[test]
    fn initial_load_unchanged_then_content_change() {
        let file = TempFile::new("modify");
        file.write("title = \"First\"\ncell_width = 9\n");
        let mut watcher = ConfigWatcher::new_at(file.path());

        let first = expect_reloaded(&mut watcher);
        assert_eq!(first.title, "First");
        assert_eq!(first.cell_width, 9);
        assert_eq!(first.cell_height, WindowConfig::default().cell_height);
        assert!(watcher.last_modified().is_some() || watcher.last_len().is_some());
        assert_eq!(
            watcher.last_len(),
            Some(fs::metadata(file.path()).expect("meta").len())
        );
        assert!(matches!(watcher.poll(), ReloadResult::Unchanged));

        // Longer content guarantees a size change even on coarse mtime clocks.
        file.write("title = \"Second configuration with a longer title\"\ncell_width = 12\n");
        let second = expect_reloaded(&mut watcher);
        assert_eq!(second.title, "Second configuration with a longer title");
        assert_eq!(second.cell_width, 12);
        assert_eq!(second.cell_height, first.cell_height);
        assert!(watcher.poll().is_unchanged());
    }

    #[test]
    fn invalid_toml_reports_error_and_keeps_last_good_state() {
        let file = TempFile::new("invalid");
        file.write("title = \"Good\"\n");
        let mut watcher = ConfigWatcher::new_at(file.path());

        let good = expect_reloaded(&mut watcher);
        assert_eq!(good.title, "Good");
        let good_len = watcher.last_len();
        let good_modified = watcher.last_modified();
        assert!(good_len.is_some());

        file.write("title = \n");
        match watcher.poll() {
            ReloadResult::Error(error) => {
                let message = error.to_string();
                assert!(
                    message.contains("invalid TOML"),
                    "unexpected error: {message}"
                );
            }
            other => panic!("expected Error, got {other:?}"),
        }
        // The failed read does not become the new baseline.
        assert_eq!(watcher.last_len(), good_len);
        assert_eq!(watcher.last_modified(), good_modified);
        assert!(matches!(watcher.poll(), ReloadResult::Error(_)));

        // Fixing the file recovers, even after repeated errors.
        file.write("title = \"Recovered\"\ncell_width = 11\n");
        let recovered = expect_reloaded(&mut watcher);
        assert_eq!(recovered.title, "Recovered");
        assert_eq!(recovered.cell_width, 11);
        assert!(watcher.poll().is_unchanged());
    }

    #[test]
    fn validation_error_is_reported_as_config_error() {
        let file = TempFile::new("validation");
        file.write("cell_width = 0\n");
        let mut watcher = ConfigWatcher::new_at(file.path());
        match watcher.poll() {
            ReloadResult::Error(error) => {
                assert!(
                    error.to_string().contains("cell_width"),
                    "unexpected error: {error}"
                );
            }
            other => panic!("expected Error, got {other:?}"),
        }
        assert_eq!(watcher.last_len(), None);
        // Nothing was loaded, so the next poll still reports the error.
        assert!(matches!(watcher.poll(), ReloadResult::Error(_)));

        file.write("cell_width = 9\n");
        assert_eq!(expect_reloaded(&mut watcher).cell_width, 9);
        assert!(watcher.poll().is_unchanged());
    }

    #[test]
    fn deleting_file_reloads_defaults_once_then_unchanged() {
        let file = TempFile::new("delete");
        file.write("title = \"Custom\"\n");
        let mut watcher = ConfigWatcher::new_at(file.path());
        assert_eq!(expect_reloaded(&mut watcher).title, "Custom");
        assert!(watcher.last_len().is_some());

        fs::remove_file(file.path()).expect("remove temp config");
        match watcher.poll() {
            ReloadResult::Reloaded(config) => assert_eq!(config, WindowConfig::default()),
            other => panic!("expected defaults after delete, got {other:?}"),
        }
        assert_eq!(watcher.last_modified(), None);
        assert_eq!(watcher.last_len(), None);
        assert!(watcher.poll().is_unchanged());

        // Recreating the file loads it again after the missing state.
        file.write("title = \"Back\"\n");
        assert_eq!(expect_reloaded(&mut watcher).title, "Back");
        assert!(watcher.poll().is_unchanged());
    }

    #[test]
    fn reloader_applies_valid_configs_and_keeps_last_good_on_error() {
        let file = TempFile::new("reloader");
        file.write("title = \"One\"\n");
        let mut watcher = ConfigWatcher::new_at(file.path());
        let first = expect_reloaded(&mut watcher);
        let mut reloader = ConfigReloader::new(watcher, first.clone());
        assert_eq!(reloader.current(), &first);
        assert_eq!(reloader.last_error(), None);

        match reloader.poll() {
            ReloadEvent::Unchanged => {}
            other => panic!("expected Unchanged, got {other:?}"),
        }

        file.write("title = \"Two\"\ncell_width = 11\n");
        match reloader.poll() {
            ReloadEvent::Applied(config) => {
                assert_eq!(config.title, "Two");
                assert_eq!(config.cell_width, 11);
                assert_eq!(reloader.current(), &config);
            }
            other => panic!("expected Applied, got {other:?}"),
        }

        file.write("title = \n");
        match reloader.poll() {
            ReloadEvent::Error {
                message,
                first_report,
            } => {
                assert!(message.contains("invalid TOML"), "{message}");
                assert!(first_report);
                assert_eq!(reloader.last_error(), Some(message.as_str()));
            }
            other => panic!("expected Error, got {other:?}"),
        }
        // Last good config survives the failed reload.
        assert_eq!(reloader.current().title, "Two");
        assert_eq!(reloader.current().cell_width, 11);
        match reloader.poll() {
            ReloadEvent::Error {
                first_report,
                message,
            } => {
                assert!(!first_report);
                assert!(message.contains("invalid TOML"));
            }
            other => panic!("expected repeated Error, got {other:?}"),
        }

        file.write("title = \"Three\"\n");
        match reloader.poll() {
            ReloadEvent::Applied(config) => {
                assert_eq!(config.title, "Three");
                assert_eq!(reloader.last_error(), None);
            }
            other => panic!("expected recovery, got {other:?}"),
        }
    }

    #[test]
    fn unchanged_result_accessors_and_into_config() {
        let unchanged = ReloadResult::Unchanged;
        assert!(unchanged.is_unchanged());
        assert!(unchanged.config().is_none());
        assert!(unchanged.error().is_none());
        assert!(unchanged.into_config().is_none());

        let reloaded = ReloadResult::Reloaded(WindowConfig::default());
        assert!(!reloaded.is_unchanged());
        assert_eq!(
            reloaded.config().map(|config| config.title.as_str()),
            Some("Corvnox Terminal")
        );
        assert!(reloaded.error().is_none());
        assert!(reloaded.into_config().is_some());
    }
}
