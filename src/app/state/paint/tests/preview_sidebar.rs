// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin preview sidebar and status bar painting.

use crate::ui::{Canvas, ChromeGeometry, UiFont};

use super::super::palette::Palette;
use super::super::sidebar::paint_sidebar;
use super::super::status_bar::paint_status_bar;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_preview_sidebar(
    canvas: &mut Canvas,
    colors: &Palette,
    chrome: &ChromeGeometry,
    font: &mut UiFont,
    small: &mut UiFont,
    titles: &[String],
    width: u32,
    height: u32,
) {
    let skin = &chrome.skin;
    if chrome.sidebar_width > 0 {
        let bar = chrome.sidebar_rect(width, height);
        let modules = ["Titlebar", "Tab bar", "Menu bar", "Status bar", "Sidebar"];
        paint_sidebar(
            canvas,
            colors,
            font,
            small,
            bar,
            skin,
            1.0,
            titles,
            &[2, 1],
            0,
            &modules,
        );
    }
    if chrome.status_bar_height > 0 {
        let bar = chrome.status_bar_rect(width, height);
        paint_status_bar(
            canvas,
            colors,
            small,
            bar,
            "120x36   •   2 panes   •   2 tabs   •   Corvnox",
            1.0,
        );
    }
}
