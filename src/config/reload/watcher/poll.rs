// SPDX-License-Identifier: GPL-3.0-or-later

//! Polling logic for [`ConfigWatcher`].

use super::schema::ConfigWatcher;
use crate::config::{ConfigError, ReloadResult, WindowConfig};

impl ConfigWatcher {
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
