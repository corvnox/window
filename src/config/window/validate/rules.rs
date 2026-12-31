// SPDX-License-Identifier: GPL-3.0-or-later

//! Validation entry point.

use super::{effects, features, identity, scalars, tabs, theme};
use crate::config::{ConfigError, WindowConfig};

impl WindowConfig {
    /// Validates all cross-field invariants without touching the filesystem.
    pub fn validate(&self) -> Result<(), ConfigError> {
        scalars::validate_base(self)?;
        tabs::validate_indicator(self)?;
        scalars::validate_dimensions(self)?;
        effects::validate(self)?;
        identity::validate(self)?;
        tabs::validate(self)?;
        theme::validate(self)?;
        features::validate(self)?;
        Ok(())
    }
}
