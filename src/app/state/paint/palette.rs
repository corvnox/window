// SPDX-License-Identifier: GPL-3.0-or-later

//! UI chrome color palette derived from the active theme.

use crate::ui::{Color, UiTheme};

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub(crate) chrome_bg: Color,
    pub(crate) fg: Color,
    pub(crate) muted: Color,
    pub(crate) hairline: Color,
    pub(crate) panel: Color,
    pub(crate) recessed: Color,
    pub(crate) accent: Color,
    pub(crate) select: Color,
    pub(crate) shadow: Color,
    pub(crate) light: bool,
}

pub(crate) fn theme_palette(theme: UiTheme) -> Palette {
    let ui_bg = Color::from_rgb(theme.ui_background);
    let fg = Color::from_rgb(theme.ui_foreground);
    let light = ui_bg.is_light();
    let white = Color::WHITE;
    let black = Color::BLACK;
    let panel = if light {
        ui_bg.mix(white, 72)
    } else {
        ui_bg.mix(white, 8)
    };
    let recessed = if light {
        ui_bg.mix(black, 8)
    } else {
        ui_bg.mix(black, 34)
    };
    let hairline = if light {
        ui_bg.mix(black, 18).with_alpha(170)
    } else {
        ui_bg.mix(white, 15).with_alpha(150)
    };
    let muted = fg.mix(ui_bg, 42);
    let accent = Color::from_rgb(theme.focus);
    let select = accent.mix(ui_bg, if light { 82 } else { 74 });
    Palette {
        chrome_bg: if light {
            ui_bg.mix(white, 18)
        } else {
            ui_bg.mix(white, 2)
        },
        fg,
        muted,
        hairline,
        panel,
        recessed,
        accent,
        select,
        shadow: Color::rgba(0, 0, 0, if light { 46 } else { 130 }),
        light,
    }
}
