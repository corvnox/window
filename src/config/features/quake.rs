// SPDX-License-Identifier: GPL-3.0-or-later

//! Quick terminal / dropdown configuration (`[quake]`).

use serde::{Deserialize, Serialize};

/// Slide-down quick terminal options.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct QuakeConfig {
    /// Enable quick-terminal toggle actions.
    pub enabled: bool,
    /// Visible width percentage (`30..=100`).
    pub width_percent: u32,
    /// Visible height percentage (`20..=100`).
    pub height_percent: u32,
    /// Anchor to the top edge instead of bottom.
    pub top: bool,
    /// Focus the pane when shown.
    pub focus_on_show: bool,
}

impl Default for QuakeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            width_percent: 80,
            height_percent: 40,
            top: true,
            focus_on_show: true,
        }
    }
}
