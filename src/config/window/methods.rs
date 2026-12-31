// SPDX-License-Identifier: GPL-3.0-or-later

//! Window configuration helper methods and TOML parsing.

use super::schema::WindowConfig;
use crate::config::ConfigError;

impl WindowConfig {
    /// Pixel size of the initial grid including terminal padding.
    #[must_use]
    pub fn initial_size(&self) -> (u32, u32) {
        let pad = self.padding.saturating_mul(2);
        (
            self.initial_cols
                .saturating_mul(self.cell_width)
                .saturating_add(pad),
            self.initial_rows
                .saturating_mul(self.cell_height)
                .saturating_add(pad),
        )
    }

    /// Effective system-font preference (`use_system_font` alias wins).
    #[must_use]
    pub fn system_font_enabled(&self) -> bool {
        self.use_system_font.unwrap_or(self.font.use_system)
    }

    /// Updates the effective system-font preference, clearing the alias.
    pub fn set_system_font(&mut self, enabled: bool) {
        self.use_system_font = None;
        self.font.use_system = enabled;
    }

    /// Parses and validates a TOML document.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        let config: Self = toml::from_str(text)
            .map_err(|error| ConfigError::new(format!("invalid TOML: {error}")))?;
        config.validate()?;
        Ok(config)
    }
}
