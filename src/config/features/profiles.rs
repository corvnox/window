// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal profiles configuration (`[profiles]`).

use serde::{Deserialize, Serialize};

/// Profile discovery and embedded profile entries.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProfilesConfig {
    /// Load embedded and directory profiles.
    pub enabled: bool,
    /// Optional bounded profile directory (defaults to XDG `corvnox/profiles`).
    pub directory: Option<String>,
    /// Maximum profiles loaded (`1..=64`).
    pub max_profiles: usize,
    /// Maximum TOML bytes per profile file (`256..=65536`).
    pub max_file_bytes: usize,
    /// Embedded profiles from `window.conf`.
    pub entries: Vec<ProfileEntryConfig>,
}

impl Default for ProfilesConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            directory: None,
            max_profiles: 32,
            max_file_bytes: 16_384,
            entries: Vec::new(),
        }
    }
}

/// One embedded terminal profile; secrets are rejected, env is allowlisted.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProfileEntryConfig {
    /// Unique profile id shown in actions/palette (`1..=64` id chars).
    pub name: String,
    /// Shell program path or name; empty inherits `$SHELL`.
    pub shell: String,
    /// Optional working directory (no control characters).
    pub cwd: Option<String>,
    /// Environment variable names copied from the host environment.
    pub env_allowlist: Vec<String>,
    /// Optional theme preset name (berlin/london/dracula/solarized-dark).
    pub theme: Option<String>,
}

impl Default for ProfileEntryConfig {
    fn default() -> Self {
        Self {
            name: "default".to_owned(),
            shell: String::new(),
            cwd: None,
            env_allowlist: Vec::new(),
            theme: None,
        }
    }
}
