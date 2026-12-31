// SPDX-License-Identifier: GPL-3.0-or-later

//! Input broadcast configuration (`[broadcast]`).

use serde::{Deserialize, Serialize};

/// Opt-in broadcast of keyboard input to multiple visible panes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BroadcastConfig {
    /// Allow enabling broadcast mode.
    pub enabled: bool,
    /// Maximum panes receiving broadcast input (`1..=32`).
    pub max_panes: usize,
}

impl Default for BroadcastConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_panes: 8,
        }
    }
}
