// SPDX-License-Identifier: GPL-3.0-or-later

//! Watcher state and construction accessors.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::config::default_path;

/// Polling watcher for the window configuration file.
///
/// The watcher is a plain state machine with no background thread or OS
/// notification dependency. Poll it from the event loop or a timer. The first
/// poll always reports `Reloaded` or `Error`; later polls compare file
/// existence, modification time and length before re-reading the file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConfigWatcher {
    pub(super) path: Option<PathBuf>,
    pub(super) last_modified: Option<SystemTime>,
    pub(super) last_len: Option<u64>,
    // `None` before the first poll, `Some(false)` for a missing file and
    // `Some(true)` for a loaded file. Lets missing -> missing be `Unchanged`
    // while the first missing poll still returns defaults.
    pub(super) last_exists: Option<bool>,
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
}
