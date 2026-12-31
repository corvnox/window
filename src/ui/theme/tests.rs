// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_render::{Rgb8, Theme};

use super::{UiTheme, mix};
use crate::config::ThemeConfig;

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
    assert_eq!(theme.focus, Rgb8::new(255, 255, 255));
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
