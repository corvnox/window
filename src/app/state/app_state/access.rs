// SPDX-License-Identifier: GPL-3.0-or-later

//! Active tab accessors and config persistence path handling.

use std::path::{Path, PathBuf};

use crate::app::state::AppState;
use crate::config::WindowConfig;

use crate::app::state::Tab;

impl AppState {
    pub(crate) fn active_tab(&self) -> &Tab {
        &self.tabs[self.active]
    }

    pub(crate) fn active_tab_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }

    /// Sets the config file persisted by settings-modal commits.
    ///
    /// `None` disables persistence (used by tests and environments without a
    /// config path); the host sets an explicit or default path at startup.
    pub fn set_config_path(&mut self, path: Option<PathBuf>) {
        self.config_path = path;
    }

    /// Config file path used for settings persistence, if any.
    #[must_use]
    pub fn config_path(&self) -> Option<&Path> {
        self.config_path.as_deref()
    }

    /// Persists a committed config when a real config path is in use; write
    /// failures are logged and keep the previous file intact.
    pub(crate) fn persist_config(&self, config: &WindowConfig) {
        let Some(path) = self.config_path.as_deref() else {
            return;
        };
        if let Err(error) = crate::config::save_atomic(path, config) {
            eprintln!("window: could not save config: {error}");
        }
    }
}
