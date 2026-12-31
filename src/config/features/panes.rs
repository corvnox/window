// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane resizing, saved layouts and zoom configuration (`[panes]`).

use serde::{Deserialize, Serialize};

/// Pane divider drag, keyboard resize and saved layout options.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PanesConfig {
    /// Ratio step for keyboard pane resize (`0.01..=0.5`).
    pub keyboard_step: f32,
    /// Divider hit-test thickness in logical pixels (`1..=32`).
    pub divider_hit_px: u32,
    /// Maximum named saved layouts (`1..=64`).
    pub max_saved_layouts: usize,
    /// Maximum panes created per tab (`1..=64`).
    pub max_panes_per_tab: usize,
    /// Allow per-pane zoom independent of window font zoom.
    pub per_pane_zoom: bool,
}

impl Default for PanesConfig {
    fn default() -> Self {
        Self {
            keyboard_step: 0.05,
            divider_hit_px: 4,
            max_saved_layouts: 16,
            max_panes_per_tab: 16,
            per_pane_zoom: true,
        }
    }
}
