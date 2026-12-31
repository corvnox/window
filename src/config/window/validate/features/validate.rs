// SPDX-License-Identifier: GPL-3.0-or-later

//! Feature configuration validation entry point.

use super::super::super::schema::WindowConfig;
use crate::config::ConfigError;

pub(crate) fn validate(config: &WindowConfig) -> Result<(), ConfigError> {
    super::content::validate(config)?;
    super::layout::validate(config)?;
    super::security::validate(config)?;
    super::shortcuts::validate(config)?;
    super::text::validate(config)?;
    Ok(())
}
