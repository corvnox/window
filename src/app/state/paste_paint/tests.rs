// SPDX-License-Identifier: GPL-3.0-or-later

//! Paste confirmation modal painting tests.

use crate::app::state::paint::theme_palette;
use crate::clipboard::PasteRisk;
use crate::config::ThemeConfig;
use crate::ui::{Canvas, PasteConfirmState, UiFont, UiTheme};

use super::overlay::paint_paste_overlay;

#[test]
fn paints_confirm_modal_on_normal_and_tiny_canvases() {
    let colors = theme_palette(UiTheme::from_config(&ThemeConfig::default()));
    let mut font = UiFont::system(13.0, 1.0);
    let mut small = UiFont::system(11.0, 1.0);
    let mut paste = PasteConfirmState::default();
    let risk = PasteRisk::assess("a\nb");
    paste.open("a\nb".to_owned(), risk);
    let mut canvas = Canvas::new(640, 360);
    paint_paste_overlay(
        &mut canvas,
        &colors,
        &mut font,
        &mut small,
        640,
        360,
        &paste,
        1.0,
    );
    assert_eq!(canvas.width(), 640);
    let mut tiny = Canvas::new(32, 24);
    paint_paste_overlay(
        &mut tiny, &colors, &mut font, &mut small, 32, 24, &paste, 1.0,
    );
    assert_eq!(tiny.width(), 32);
}
