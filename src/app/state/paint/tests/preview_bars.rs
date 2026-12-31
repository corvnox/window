// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin preview menu, title and tab bar painting.

use crate::config::UiConfig;
use crate::ui::{Canvas, ChromeGeometry, TitlebarGeometry, UiFont, heading_layout, menu_groups};

use super::super::menu_bar::paint_menu_bar;
use super::super::palette::Palette;
use super::super::tab_bar::paint_tab_bar;
use super::super::titlebar::paint_titlebar;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_preview_bars(
    canvas: &mut Canvas,
    colors: &Palette,
    chrome: &ChromeGeometry,
    font: &mut UiFont,
    small: &mut UiFont,
    titles: &[String],
    ui_config: &UiConfig,
    width: u32,
    height: u32,
) {
    let skin = &chrome.skin;
    let groups = menu_groups(skin);
    let menu_rect = chrome.menu_bar_rect(width, height);
    if chrome.menu_bar_height > 0 && menu_rect.height > 0 {
        let headings = heading_layout(small, menu_rect, &groups, 1.0);
        paint_menu_bar(
            canvas,
            colors,
            small,
            &groups,
            &headings,
            None,
            winit::dpi::PhysicalPosition::new(-1.0, -1.0),
            1.0,
        );
    }
    if chrome.titlebar_height > 0
        && let Some(geometry) = TitlebarGeometry::from_definition(
            width,
            chrome.titlebar_height,
            chrome.menu_bar_height,
            skin,
            1.0,
        )
    {
        paint_titlebar(
            canvas,
            colors,
            font,
            geometry,
            skin,
            1.0,
            "Corvnox Terminal",
            None,
        );
    }
    if chrome.tab_bar_height > 0 {
        let bar = chrome.tab_bar_rect(width, height);
        paint_tab_bar(
            canvas,
            colors,
            font,
            bar,
            skin,
            1.0,
            titles,
            0,
            ui_config.tab_width,
            ui_config.tabs.clone(),
            &[],
            None,
        );
    }
}
