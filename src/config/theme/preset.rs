// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in theme preset identifiers and cycling.

use std::str::FromStr;

use serde::{Deserialize, Serialize};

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
