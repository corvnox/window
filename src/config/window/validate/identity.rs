// SPDX-License-Identifier: GPL-3.0-or-later

//! Title, skin and font identity validation.

use super::super::schema::WindowConfig;
use crate::config::{ConfigError, skin};

pub(super) fn validate(config: &WindowConfig) -> Result<(), ConfigError> {
    if config.title.is_empty()
        || config.title.chars().count() > 256
        || config.title.chars().any(char::is_control)
    {
        return Err(ConfigError::new("title must be 1..=256 printable chars"));
    }
    if !skin::is_valid_skin_name(&config.ui.skin) {
        return Err(ConfigError::new(format!(
            "ui.skin must be 1..={} lowercase ascii [a-z0-9_-] id, got {:?}",
            corvnox_skins::MAX_SKIN_NAME_LEN,
            config.ui.skin
        )));
    }
    if let Some(family) = &config.font.family {
        validate_font_text("font.family", family, 128)?;
    }
    if let Some(path) = &config.font.path {
        validate_font_text("font.path", path, 512)?;
    }
    Ok(())
}

fn validate_font_text(name: &str, value: &str, max_chars: usize) -> Result<(), ConfigError> {
    if value.trim().is_empty()
        || value.chars().count() > max_chars
        || value.chars().any(char::is_control)
    {
        return Err(ConfigError::new(format!(
            "{name} must be 1..={max_chars} printable chars"
        )));
    }
    Ok(())
}
