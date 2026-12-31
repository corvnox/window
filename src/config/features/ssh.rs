// SPDX-License-Identifier: GPL-3.0-or-later

//! Optional SSH panel helper configuration (`[ssh_panel]`).

use serde::{Deserialize, Serialize};

/// Out-of-process `corvnox-ssh` helper integration; disabled by default and
/// gated on explicit network/spawn capabilities.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SshPanelConfig {
    /// Enable the optional SSH panel actions.
    pub enabled: bool,
    /// Helper executable name or absolute path.
    pub helper: String,
    /// Explicit network capability opt-in.
    pub allow_network: bool,
    /// Explicit process-spawn capability opt-in.
    pub allow_spawn: bool,
    /// Subprocess timeout in milliseconds (`100..=10000`).
    pub timeout_ms: u64,
    /// Maximum listed profiles (`1..=64`).
    pub max_profiles: usize,
    /// Maximum helper output bytes (`1024..=262144`).
    pub max_output_bytes: usize,
}

impl Default for SshPanelConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            helper: "corvnox-ssh".to_owned(),
            allow_network: false,
            allow_spawn: false,
            timeout_ms: 1500,
            max_profiles: 32,
            max_output_bytes: 65_536,
        }
    }
}
