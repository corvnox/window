// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar module painting stage.

use corvnox_skins::SkinDefinition;

use crate::app::state::AppState;
use crate::ui::Canvas;

use super::super::palette::Palette;
use super::super::sidebar::paint_sidebar;

impl AppState {
    pub(super) fn paint_sidebar_stage(
        &mut self,
        canvas: &mut Canvas,
        width: u32,
        height: u32,
        colors: &Palette,
        skin: &SkinDefinition,
        scale: f32,
    ) {
        if self.chrome.sidebar_width == 0 {
            return;
        }
        let bar = self.chrome.sidebar_rect(width, height);
        if bar.width == 0 || bar.height == 0 {
            return;
        }
        let tab_titles: Vec<String> = self.tabs.iter().map(|tab| tab.title.clone()).collect();
        let tab_pane_counts: Vec<usize> = self.tabs.iter().map(|tab| tab.sessions.len()).collect();
        let modules: Vec<&'static str> = self
            .resolved_modules()
            .iter()
            .map(|module| module.label())
            .collect();
        let active = self.active;
        paint_sidebar(
            canvas,
            colors,
            &mut self.ui_font,
            &mut self.ui_small,
            bar,
            skin,
            scale,
            &tab_titles,
            &tab_pane_counts,
            active,
            &modules,
        );
    }
}
