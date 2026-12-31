// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab and tab strip validation.

use super::super::schema::WindowConfig;
use crate::config::{ConfigError, parse_hex_color, ui};

pub(super) fn validate_indicator(config: &WindowConfig) -> Result<(), ConfigError> {
    if let Some(indicator) = &config.ui.tab_indicator
        && indicator.parse::<corvnox_skins::AccentPosition>().is_err()
    {
        return Err(ConfigError::new(format!(
            "ui.tab_indicator must be none, top, bottom/line or dot, got {indicator:?}"
        )));
    }
    Ok(())
}

pub(super) fn validate(config: &WindowConfig) -> Result<(), ConfigError> {
    for (name, color) in [
        ("ui.tabs.strip_bg", &config.ui.tabs.strip_bg),
        ("ui.tabs.active_bg", &config.ui.tabs.active_bg),
        ("ui.tabs.active_fg", &config.ui.tabs.active_fg),
        ("ui.tabs.inactive_bg", &config.ui.tabs.inactive_bg),
        ("ui.tabs.inactive_fg", &config.ui.tabs.inactive_fg),
        ("ui.tabs.accent", &config.ui.tabs.accent),
    ] {
        if let Some(value) = color
            && parse_hex_color(value).is_none()
        {
            return Err(ConfigError::new(format!(
                "{name} must be #rrggbb, got {value:?}"
            )));
        }
    }
    if config.ui.tabs.color_rules.len() > ui::MAX_TAB_COLOR_RULES {
        return Err(ConfigError::new(format!(
            "ui.tabs.color_rules must have at most {} entries, got {}",
            ui::MAX_TAB_COLOR_RULES,
            config.ui.tabs.color_rules.len()
        )));
    }
    for (index, rule) in config.ui.tabs.color_rules.iter().enumerate() {
        if rule.match_title.is_none() && rule.match_cwd.is_none() {
            return Err(ConfigError::new(format!(
                "ui.tabs.color_rules[{index}] needs match_title and/or match_cwd"
            )));
        }
        for (name, pattern) in [
            ("match_title", &rule.match_title),
            ("match_cwd", &rule.match_cwd),
        ] {
            if let Some(pattern) = pattern
                && (pattern.is_empty()
                    || pattern.chars().count() > ui::MAX_TAB_MATCH_PATTERN_CHARS
                    || pattern.chars().any(char::is_control))
            {
                return Err(ConfigError::new(format!(
                    "ui.tabs.color_rules[{index}].{name} must be 1..={} printable chars",
                    ui::MAX_TAB_MATCH_PATTERN_CHARS
                )));
            }
        }
        for (name, color) in [
            ("active_bg", &rule.active_bg),
            ("active_fg", &rule.active_fg),
            ("inactive_bg", &rule.inactive_bg),
            ("inactive_fg", &rule.inactive_fg),
            ("accent", &rule.accent),
        ] {
            if let Some(value) = color
                && parse_hex_color(value).is_none()
            {
                return Err(ConfigError::new(format!(
                    "ui.tabs.color_rules[{index}].{name} must be #rrggbb, got {value:?}"
                )));
            }
        }
    }
    Ok(())
}
