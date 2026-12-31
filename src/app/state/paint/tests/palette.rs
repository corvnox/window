// SPDX-License-Identifier: GPL-3.0-or-later

//! Palette overlay tiny canvas clipping tests.

use crate::config::ThemeConfig;
use crate::ui::{Canvas, PaletteState, UiFont, UiTheme};

use super::super::overlays::paint_palette_overlay;
use super::super::theme_palette;

#[test]
fn palette_panel_and_canvas_clip_safely_on_tiny_windows() {
    let mut font = UiFont::system(13.0, 1.0);
    let mut small = UiFont::system(11.0, 1.0);
    let palette = theme_palette(UiTheme::from_config(&ThemeConfig::default()));
    let mut canvas = Canvas::new(32, 24);
    let state = PaletteState::new();
    paint_palette_overlay(
        &mut canvas,
        &palette,
        &mut font,
        &mut small,
        32,
        24,
        &state,
        1.0,
    );
    assert_eq!(canvas.width(), 32);
}
