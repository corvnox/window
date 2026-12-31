// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme color and ANSI palette validation.

use super::super::schema::WindowConfig;
use crate::config::{ConfigError, parse_hex_color, theme};

pub(super) fn validate(config: &WindowConfig) -> Result<(), ConfigError> {
    for (name, color) in [
        ("theme.background", &config.theme.background),
        ("theme.foreground", &config.theme.foreground),
        ("theme.cursor", &config.theme.cursor),
        ("theme.ui_background", &config.theme.ui_background),
        ("theme.ui_foreground", &config.theme.ui_foreground),
        ("theme.border", &config.theme.border),
        ("theme.focus", &config.theme.focus),
        ("theme.selection_bg", &config.theme.selection_bg),
        ("theme.selection_fg", &config.theme.selection_fg),
    ] {
        if parse_hex_color(color).is_none() {
            return Err(ConfigError::new(format!(
                "{name} must be #rrggbb, got {color:?}"
            )));
        }
    }
    for (name, value) in &config.theme.palette {
        if !theme::ANSI_NAMES.contains(&name.as_str()) || parse_hex_color(value).is_none() {
            return Err(ConfigError::new(format!(
                "theme.palette.{name} must be a named ANSI color with #rrggbb value"
            )));
        }
    }
    Ok(())
}
