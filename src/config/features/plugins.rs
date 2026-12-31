// SPDX-License-Identifier: GPL-3.0-or-later

//! Declarative plugin surface configuration (`[plugins]`).

use serde::{Deserialize, Serialize};

/// Pure declarative plugin surfaces (status/sidebar/overlays), no native ABI.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PluginsConfig {
    /// Enable declarative plugin surface rendering models.
    pub enabled: bool,
    /// Maximum plugin surfaces (`1..=32`).
    pub max_surfaces: usize,
    /// Maximum widgets per surface (`1..=64`).
    pub max_widgets: usize,
    /// Allowed surface kinds (`status`, `sidebar`, `overlay`).
    pub surfaces: Vec<String>,
}

impl Default for PluginsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_surfaces: 8,
            max_widgets: 16,
            surfaces: Vec::new(),
        }
    }
}
