// SPDX-License-Identifier: GPL-3.0-or-later

//! Hex theme tokens converted into renderer colors and UI chrome colors.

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
            background: color(&config.background, [12, 12, 12]),
            foreground: color(&config.foreground, [204, 204, 204]),
            cursor: color(&config.cursor, [255, 255, 255]),
            ui_background: color(&config.ui_background, [24, 24, 24]),
            ui_foreground: color(&config.ui_foreground, [204, 204, 204]),
            border: color(&config.border, [48, 48, 48]),
            focus: color(&config.focus, [79, 163, 255]),
            selection_bg: color(&config.selection_bg, [38, 79, 120]),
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

/// Linear blend of two RGB colors: `percent_b` is the share of `b` (0..=100).
#[must_use]
pub fn mix(a: Rgb8, b: Rgb8, percent_b: u8) -> Rgb8 {
    let p = u16::from(percent_b.min(100));
    let mix = |x: u8, y: u8| -> u8 {
        let x = u16::from(x);
        let y = u16::from(y);
        u8::try_from((x * (100 - p) + y * p) / 100).unwrap_or(x as u8)
    };
    Rgb8::new(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_theme_tokens_and_falls_back_on_invalid_colors() {
        let config = ThemeConfig {
            background: "#010203".to_owned(),
            selection_bg: "#102030".to_owned(),
            selection_fg: "#a0b0c0".to_owned(),
            focus: "not-a-color".to_owned(),
            ..ThemeConfig::default()
        };
        let theme = UiTheme::from_config(&config);
        assert_eq!(theme.background, Rgb8::new(1, 2, 3));
        assert_eq!(theme.selection_bg, Rgb8::new(16, 32, 48));
        assert_eq!(theme.selection_fg, Rgb8::new(160, 176, 192));
        assert_eq!(theme.focus, Rgb8::new(79, 163, 255));
        assert_eq!(
            theme.render_theme(),
            Theme {
                background: Some(Rgb8::new(1, 2, 3)),
                foreground: Some(theme.foreground),
                cursor: Some(theme.cursor),
            }
        );
    }

    #[test]
    fn mix_interpolates_and_clamps_percentage() {
        let black = Rgb8::new(0, 0, 0);
        let white = Rgb8::new(200, 100, 50);
        assert_eq!(mix(black, white, 0), black);
        assert_eq!(mix(black, white, 100), white);
        assert_eq!(mix(black, white, 200), white);
        assert_eq!(mix(black, white, 50), Rgb8::new(100, 50, 25));
    }
}
