// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility tree and AT-SPI bridge configuration (`[a11y]`).

use serde::{Deserialize, Serialize};

/// Accessibility tree/AT-SPI bridge options.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct A11yConfig {
    /// Include additional controls, tabs, panes and IME status in snapshots.
    pub enabled: bool,
    /// Emit AT-SPI bridge snapshots through the dependency-free adapter seam.
    pub atspi_bridge: bool,
    /// Include IME composition status in the accessibility tree.
    pub include_ime: bool,
    /// Maximum nodes kept in an accessibility snapshot (`1..=4096`).
    pub max_nodes: usize,
}

impl Default for A11yConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            atspi_bridge: false,
            include_ime: true,
            max_nodes: 512,
        }
    }
}
