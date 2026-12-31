// SPDX-License-Identifier: GPL-3.0-or-later

//! Concrete token tables for built-in theme presets.

use super::config::ThemeConfig;
use super::preset::ThemePreset;

impl ThemePreset {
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
