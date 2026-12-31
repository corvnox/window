// SPDX-License-Identifier: GPL-3.0-or-later

//! Menu bar painting stage and dropdown layout handoff.

use crate::ui::MenuGroup;
use corvnox_skins::SkinDefinition;

use crate::app::state::AppState;
use crate::panes::Rect;
use crate::ui::{Canvas, HeadingLayout, heading_layout, menu_groups};

use super::super::menu_bar::paint_menu_bar;
use super::super::palette::Palette;

pub(super) struct MenuLayout {
    pub(super) groups: Vec<&'static MenuGroup>,
    pub(super) headings: Vec<HeadingLayout>,
    pub(super) menu_rect: Rect,
}

impl AppState {
    pub(super) fn paint_menu_stage(
        &mut self,
        canvas: &mut Canvas,
        width: u32,
        height: u32,
        colors: &Palette,
        skin: &SkinDefinition,
        scale: f32,
    ) -> MenuLayout {
        let menu_rect = self.chrome.menu_bar_rect(width, height);
        let mut groups: Vec<&'static MenuGroup> = Vec::new();
        let mut headings: Vec<HeadingLayout> = Vec::new();
        if self.chrome.menu_bar_height > 0 && menu_rect.height > 0 {
            groups = menu_groups(skin);
            headings = heading_layout(&mut self.ui_small, menu_rect, &groups, scale);
            let menu_open = self.menu_open;
            let cursor = self.cursor;
            paint_menu_bar(
                canvas,
                colors,
                &mut self.ui_small,
                &groups,
                &headings,
                menu_open,
                cursor,
                scale,
            );
        }
        MenuLayout {
            groups,
            headings,
            menu_rect,
        }
    }
}
