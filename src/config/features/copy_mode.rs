// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard copy-mode configuration (`[copy_mode]`).

use serde::{Deserialize, Serialize};

/// Copy-mode movement and availability options.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CopyModeConfig {
    /// Allow entering copy mode from palette/shortcut.
    pub enabled: bool,
    /// Lines moved by a page-like jump (`1..=200`).
    pub page_lines: u32,
}

impl Default for CopyModeConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            page_lines: 10,
        }
    }
}
