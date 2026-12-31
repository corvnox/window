// SPDX-License-Identifier: GPL-3.0-or-later

//! Session/window restore configuration (`[restore]`).

use serde::{Deserialize, Serialize};

/// Bounded metadata restore options; no clipboard or secrets are persisted.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RestoreConfig {
    /// Load saved tab/pane metadata on startup.
    pub enabled: bool,
    /// Save tab/pane metadata when layout changes and on exit.
    pub save_on_change: bool,
    /// Restore saved working directories when spawning tabs/panes.
    pub restore_cwd: bool,
    /// Maximum restored tabs (`1..=64`).
    pub max_tabs: usize,
    /// Maximum restored panes per tab (`1..=64`).
    pub max_panes_per_tab: usize,
}

impl Default for RestoreConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            save_on_change: false,
            restore_cwd: true,
            max_tabs: 16,
            max_panes_per_tab: 16,
        }
    }
}
