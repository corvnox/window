// SPDX-License-Identifier: GPL-3.0-or-later

//! Parsing and validation entry point for custom skin TOML.

use corvnox_skins::SkinDefinition;

use super::schema::SkinFileDto;
use crate::config::ConfigError;

/// Parses and validates one custom skin TOML document.
pub fn parse_skin(text: &str) -> Result<SkinDefinition, ConfigError> {
    let dto: SkinFileDto = toml::from_str(text)
        .map_err(|error| ConfigError::new(format!("invalid skin TOML: {error}")))?;
    let definition = dto.into_definition()?;
    definition
        .validate()
        .map_err(|error| ConfigError::new(format!("invalid skin definition: {error}")))?;
    Ok(definition)
}
