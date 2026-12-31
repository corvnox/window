// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolved UI theme and renderer overrides.

use corvnox_render::{Rgb8, Theme};

use crate::config::{ThemeConfig, parse_hex_color};

/// Resolved visual theme for terminal pixels and UI chrome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiTheme {
    /// Terminal background override.
    pub background: Rgb8,
    /// Terminal foreground override.
    pub foreground: Rgb8,
    /// Cursor color override.
    pub cursor: Rgb8,
    /// Tab strip/chrome background.
    pub ui_background: Rgb8,
    /// Tab strip/chrome foreground.
    pub ui_foreground: Rgb8,
    /// Inactive pane border.
    pub border: Rgb8,
    /// Active pane focus border / tab accent.
    pub focus: Rgb8,
    /// Selection highlight background.
    pub selection_bg: Rgb8,
    /// Selection highlight foreground.
    pub selection_fg: Rgb8,
}

impl UiTheme {
    /// Builds resolved colors from validated config tokens.
    #[must_use]
    pub fn from_config(config: &ThemeConfig) -> Self {
        let color = |value: &str, fallback: [u8; 3]| {
            let rgb = parse_hex_color(value).unwrap_or(fallback);
            Rgb8::new(rgb[0], rgb[1], rgb[2])
        };
        Self {
            background: color(&config.background, [0, 0, 0]),
            foreground: color(&config.foreground, [204, 204, 204]),
            cursor: color(&config.cursor, [255, 255, 255]),
            ui_background: color(&config.ui_background, [0, 0, 0]),
            ui_foreground: color(&config.ui_foreground, [204, 204, 204]),
            border: color(&config.border, [51, 51, 51]),
            focus: color(&config.focus, [255, 255, 255]),
            selection_bg: color(&config.selection_bg, [51, 51, 51]),
            selection_fg: color(&config.selection_fg, [255, 255, 255]),
        }
    }

    /// Renderer theme overrides.
    #[must_use]
    pub const fn render_theme(self) -> Theme {
        Theme {
            background: Some(self.background),
            foreground: Some(self.foreground),
            cursor: Some(self.cursor),
        }
    }
}
