// SPDX-License-Identifier: GPL-3.0-or-later

//! Shortcut binding validation.

use super::super::super::schema::WindowConfig;
use crate::config::ConfigError;
use crate::config::features::{MAX_SHORTCUT_BINDINGS, MAX_SHORTCUT_CHARS};
use crate::input::Action;

pub(super) fn validate(config: &WindowConfig) -> Result<(), ConfigError> {
    let bindings = &config.shortcuts.bindings;
    if bindings.len() > MAX_SHORTCUT_BINDINGS {
        return Err(ConfigError::new(format!(
            "shortcuts.bindings must have at most {MAX_SHORTCUT_BINDINGS} entries"
        )));
    }
    for (index, binding) in bindings.iter().enumerate() {
        if Action::from_name(&binding.action).is_none() {
            return Err(ConfigError::new(format!(
                "shortcuts.bindings[{index}].action is not a known action, got {:?}",
                binding.action
            )));
        }
        let keys = &binding.keys;
        if keys.is_empty()
            || keys.chars().count() > MAX_SHORTCUT_CHARS
            || keys.chars().any(char::is_control)
        {
            return Err(ConfigError::new(format!(
                "shortcuts.bindings[{index}].keys must be 1..={MAX_SHORTCUT_CHARS} printable chars"
            )));
        }
        if let Err(message) = crate::workspace::shortcuts::parse_chord(keys) {
            return Err(ConfigError::new(format!(
                "shortcuts.bindings[{index}].keys invalid: {message}"
            )));
        }
    }
    Ok(())
}
