// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback export configuration (`[export]`).

use serde::{Deserialize, Serialize};

/// Bounded sanitized scrollback text export options.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ExportConfig {
    /// Allow the export scrollback action.
    pub enabled: bool,
    /// Maximum exported bytes (`1024..=4194304`).
    pub max_bytes: usize,
    /// Optional default file path; defaults to XDG state `corvnox/scrollback.txt`.
    pub path: Option<String>,
}

impl Default for ExportConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_bytes: 262_144,
            path: None,
        }
    }
}
