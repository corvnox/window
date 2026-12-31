// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery preview config application.

use crate::config::WindowConfig;

use super::model::Gallery;

impl Gallery {
    /// Applies the current preview entry to a cloned config.
    #[must_use]
    pub fn preview_config(&self, base: &WindowConfig) -> Option<WindowConfig> {
        let entry = self.current()?;
        let mut config = base.clone();
        config.theme.apply_preset(entry.preset);
        config.ui.skin = entry.skin.clone();
        Some(config)
    }
}

impl Gallery {
    /// Current preview index (0 when empty).
    #[must_use]
    pub fn index(&self) -> usize {
        self.index
    }
}
