// SPDX-License-Identifier: GPL-3.0-or-later

//! Window appearance settings (`[ui.window]`).

use serde::{Deserialize, Serialize};

use super::{BackgroundMode, TransparencyConfig};

/// Window appearance settings (`[ui.window]`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WindowAppearanceConfig {
    /// Background compositing mode.
    pub background: BackgroundMode,
    /// Background layer opacity (`0.0..=1.0`).
    pub opacity: f32,
    /// Enable backdrop blur.
    pub blur: bool,
    /// Whether cell background cells are transparent.
    pub transparent_cells: bool,
    /// Transparency policy and fallback behavior.
    pub transparency: TransparencyConfig,
}

impl Default for WindowAppearanceConfig {
    fn default() -> Self {
        Self {
            background: BackgroundMode::Solid,
            opacity: 1.0,
            blur: false,
            transparent_cells: false,
            transparency: TransparencyConfig::default(),
        }
    }
}
