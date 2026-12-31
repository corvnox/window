// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolved theme color tokens.

use std::collections::BTreeMap;

use corvnox_kernel::TerminalColors;
use corvnox_types::Rgb8;
use serde::Serialize;

use super::ansi::ANSI_NAMES;
use super::preset::ThemePreset;
use crate::config::parse_hex_color;

/// Resolved hex color tokens for UI chrome and terminal defaults.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ThemeConfig {
    /// Preset the resolved tokens started from.
    pub preset: ThemePreset,
    /// Terminal background (`#rrggbb`).
    pub background: String,
    /// Terminal foreground (`#rrggbb`).
    pub foreground: String,
    /// Cursor color (`#rrggbb`).
    pub cursor: String,
    /// Tab strip / chrome background (`#rrggbb`).
    pub ui_background: String,
    /// Tab strip / chrome foreground (`#rrggbb`).
    pub ui_foreground: String,
    /// Inactive pane border (`#rrggbb`).
    pub border: String,
    /// Active pane focus border (`#rrggbb`).
    pub focus: String,
    /// Selection highlight background (`#rrggbb`).
    pub selection_bg: String,
    /// Selection highlight foreground (`#rrggbb`).
    pub selection_fg: String,
    /// Optional named ANSI color overrides for new sessions.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub palette: BTreeMap<String, String>,
}

impl ThemeConfig {
    pub(super) fn tokens(preset: ThemePreset, values: [&'static str; 9]) -> Self {
        Self {
            preset,
            background: values[0].to_owned(),
            foreground: values[1].to_owned(),
            cursor: values[2].to_owned(),
            ui_background: values[3].to_owned(),
            ui_foreground: values[4].to_owned(),
            border: values[5].to_owned(),
            focus: values[6].to_owned(),
            selection_bg: values[7].to_owned(),
            selection_fg: values[8].to_owned(),
            palette: BTreeMap::new(),
        }
    }

    /// Initial colors passed to the existing session/kernel color API.
    /// Missing ANSI overrides retain the kernel defaults.
    #[must_use]
    pub fn terminal_colors(&self) -> TerminalColors {
        fn rgb(value: &str) -> Option<Rgb8> {
            let [r, g, b] = parse_hex_color(value)?;
            Some(Rgb8::new(r, g, b))
        }
        let ansi = ANSI_NAMES.map(|name| self.palette.get(name).and_then(|value| rgb(value)));
        TerminalColors {
            foreground: rgb(&self.foreground),
            background: rgb(&self.background),
            cursor: rgb(&self.cursor),
            ansi,
        }
    }

    /// Replaces all tokens with the resolved `preset`.
    pub fn apply_preset(&mut self, preset: ThemePreset) {
        *self = preset.theme();
    }
}

impl Default for ThemeConfig {
    fn default() -> Self {
        ThemePreset::Berlin.theme()
    }
}
