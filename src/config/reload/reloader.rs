// SPDX-License-Identifier: GPL-3.0-or-later

//! Stateful reloader that keeps the last good configuration.

use super::event::ReloadEvent;
use super::result::ReloadResult;
use super::watcher::ConfigWatcher;
use crate::config::WindowConfig;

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
