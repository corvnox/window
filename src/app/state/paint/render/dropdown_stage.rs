// SPDX-License-Identifier: GPL-3.0-or-later

//! Menu dropdown painting stage.

use corvnox_skins::SkinDefinition;

use crate::app::state::AppState;
use crate::ui::{Canvas, dropdown_layout, entries_for_group};

use super::super::dropdown::paint_dropdown;
use super::super::palette::Palette;
use super::menu_stage::MenuLayout;

impl AppState {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint_dropdown_stage(
        &mut self,
        canvas: &mut Canvas,
        width: u32,
        height: u32,
        colors: &Palette,
        skin: &SkinDefinition,
        scale: f32,
        menu: &MenuLayout,
    ) {
        let Some(open_index) = self.menu_open else {
            return;
        };
        let Some(group) = menu.groups.get(open_index).copied() else {
            return;
        };
        let entries = entries_for_group(&self.skins, skin, group);
        let anchor = menu
            .headings
            .iter()
            .find(|heading| heading.index == open_index)
            .map_or(menu.menu_rect, |heading| heading.rect);
        let layout = dropdown_layout(
            &mut self.ui_font,
            &mut self.ui_small,
            anchor,
            &entries,
            width,
            height,
            scale,
        );
        let cursor = self.cursor;
        paint_dropdown(
            canvas,
            colors,
            &mut self.ui_font,
            &mut self.ui_small,
            &layout,
            cursor,
            scale,
        );
    }
}
