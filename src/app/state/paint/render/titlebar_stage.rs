// SPDX-License-Identifier: GPL-3.0-or-later

//! Titlebar painting stage.

use corvnox_skins::SkinDefinition;

use crate::app::state::AppState;
use crate::ui::{Canvas, TitlebarGeometry};

use super::super::palette::Palette;
use super::super::titlebar::paint_titlebar;

impl AppState {
    pub(super) fn paint_titlebar_stage(
        &mut self,
        canvas: &mut Canvas,
        width: u32,
        colors: &Palette,
        skin: &SkinDefinition,
        scale: f32,
    ) {
        let chrome = &self.chrome;
        if chrome.titlebar_height == 0 {
            return;
        }
        let Some(geometry) = TitlebarGeometry::from_definition(
            width,
            chrome.titlebar_height,
            chrome.menu_bar_height,
            skin,
            self.scale,
        ) else {
            return;
        };
        let title = self.window_title();
        let hover = self.titlebar_hover;
        paint_titlebar(
            canvas,
            colors,
            &mut self.ui_font,
            geometry,
            skin,
            scale,
            &title,
            hover,
        );
    }
}
