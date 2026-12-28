// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in theme presets and token-override resolution.
//!
//! The TOML `[theme]` table first selects a [`ThemePreset`] and then applies
//! any explicitly written color tokens on top. Internally [`ThemeConfig`]
//! always stores resolved `#rrggbb` tokens, so consumers never have to merge
//! presets themselves.

use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize};

/// Built-in color presets selectable with `[theme] preset = "..."`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemePreset {
    /// Berlin monochrome dark palette (default; `"default"` alias).
    #[default]
    #[serde(alias = "default")]
    Berlin,
    /// London monochrome light palette (`"light"` alias).
    #[serde(alias = "light")]
    London,
    /// Dracula palette (`"darcula"` is accepted as a legacy alias).
    #[serde(alias = "darcula")]
    Dracula,
    /// Solarized dark palette (`"solarized_dark"` is accepted as an alias).
    #[serde(alias = "solarized_dark")]
    SolarizedDark,
}

impl ThemePreset {
    /// Every preset in settings display order.
    pub const ALL: [Self; 4] = [
        Self::Berlin,
        Self::London,
        Self::Dracula,
        Self::SolarizedDark,
    ];

    /// Stable token used in configuration and settings UI.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Berlin => "berlin",
            Self::London => "london",
            Self::Dracula => "dracula",
            Self::SolarizedDark => "solarized-dark",
        }
    }

    /// Next preset, wrapping past [`Self::Light`].
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Berlin => Self::London,
            Self::London => Self::Dracula,
            Self::Dracula => Self::SolarizedDark,
            Self::SolarizedDark => Self::Berlin,
        }
    }

    /// Previous preset, wrapping before [`Self::Default`].
    #[must_use]
    pub const fn previous(self) -> Self {
        match self {
            Self::Berlin => Self::SolarizedDark,
            Self::SolarizedDark => Self::Dracula,
            Self::Dracula => Self::London,
            Self::London => Self::Berlin,
        }
    }

    /// Resolves the preset into concrete hex tokens.
    #[must_use]
    pub fn theme(self) -> ThemeConfig {
        match self {
            Self::Berlin => ThemeConfig::tokens(
                self,
                [
                    "#000000", "#cccccc", "#ffffff", "#000000", "#cccccc", "#333333", "#ffffff",
                    "#333333", "#ffffff",
                ],
            ),
            Self::London => ThemeConfig::tokens(
                self,
                [
                    "#ffffff", "#333333", "#555555", "#ffffff", "#333333", "#aaaaaa", "#333333",
                    "#555555", "#ffffff",
                ],
            ),
            Self::Dracula => ThemeConfig::tokens(
                self,
                [
                    "#282a36", "#f8f8f2", "#f8f8f2", "#21222c", "#f8f8f2", "#44475a", "#bd93f9",
                    "#44475a", "#f8f8f2",
                ],
            ),
            Self::SolarizedDark => ThemeConfig::tokens(
                self,
                [
                    "#002b36", "#839496", "#93a1a1", "#073642", "#93a1a1", "#586e75", "#268bd2",
                    "#586e75", "#fdf6e3",
                ],
            ),
        }
    }
}

impl FromStr for ThemePreset {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "berlin" | "default" => Ok(Self::Berlin),
            "london" | "light" => Ok(Self::London),
            "dracula" | "darcula" => Ok(Self::Dracula),
            "solarized-dark" | "solarized_dark" | "solarizeddark" => Ok(Self::SolarizedDark),
            other => Err(format!("unknown theme preset {other:?}")),
        }
    }
}

impl std::fmt::Display for ThemePreset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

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
}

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
}

impl ThemeConfig {
    fn tokens(preset: ThemePreset, values: [&'static str; 9]) -> Self {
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
        Ok(theme)
    }
}
