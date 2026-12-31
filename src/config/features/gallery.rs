// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme/skin gallery configuration (`[gallery]`).

use serde::{Deserialize, Serialize};

/// Theme preset and skin gallery/editor model options.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GalleryConfig {
    /// Enable gallery actions/model.
    pub enabled: bool,
    /// Apply previewed presets/skins live before commit.
    pub live_preview: bool,
    /// Maximum skins listed by the gallery (`1..=128`).
    pub max_skins: usize,
}

impl Default for GalleryConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            live_preview: true,
            max_skins: 64,
        }
    }
}
