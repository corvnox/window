// SPDX-License-Identifier: GPL-3.0-or-later

//! TOML deserialization with preset resolution and token overrides.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer};

use super::config::ThemeConfig;
use super::preset::ThemePreset;

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ThemeConfigRaw {
    preset: ThemePreset,
    background: Option<String>,
    foreground: Option<String>,
    cursor: Option<String>,
    ui_background: Option<String>,
    ui_foreground: Option<String>,
    border: Option<String>,
    focus: Option<String>,
    selection_bg: Option<String>,
    selection_fg: Option<String>,
    palette: BTreeMap<String, String>,
}

impl<'de> Deserialize<'de> for ThemeConfig {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = ThemeConfigRaw::deserialize(deserializer)?;
        let mut theme = raw.preset.theme();
        if let Some(value) = raw.background {
            theme.background = value;
        }
        if let Some(value) = raw.foreground {
            theme.foreground = value;
        }
        if let Some(value) = raw.cursor {
            theme.cursor = value;
        }
        if let Some(value) = raw.ui_background {
            theme.ui_background = value;
        }
        if let Some(value) = raw.ui_foreground {
            theme.ui_foreground = value;
        }
        if let Some(value) = raw.border {
            theme.border = value;
        }
        if let Some(value) = raw.focus {
            theme.focus = value;
        }
        if let Some(value) = raw.selection_bg {
            theme.selection_bg = value;
        }
        if let Some(value) = raw.selection_fg {
            theme.selection_fg = value;
        }
        theme.palette = raw.palette;
        Ok(theme)
    }
}
