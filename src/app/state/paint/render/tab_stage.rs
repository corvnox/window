// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab bar painting stage with per-tab color resolution.

use corvnox_skins::SkinDefinition;

use crate::app::state::AppState;
use crate::ui::{Canvas, TabColorOverride};

use super::super::palette::Palette;
use super::super::tab_bar::paint_tab_bar;

impl AppState {
    pub(super) fn paint_tab_stage(
        &mut self,
        canvas: &mut Canvas,
        width: u32,
        height: u32,
        colors: &Palette,
        skin: &SkinDefinition,
        scale: f32,
    ) {
        if self.chrome.tab_bar_height == 0 {
            return;
        }
        let bar = self.chrome.tab_bar_rect(width, height);
        if bar.width == 0 || bar.height == 0 {
            return;
        }
        let active = self.active;
        let tab_titles: Vec<String> = self.tabs.iter().map(|tab| tab.title.clone()).collect();
        let tab_width_config = self.config.ui.tab_width;
        let tabs_config = self.config.ui.tabs.clone();
        let base_tab_colors = TabColorOverride::from_config(&tabs_config);
        let tab_colors: Vec<TabColorOverride> = self
            .tabs
            .iter()
            .map(|tab| {
                let cwd = tab
                    .events
                    .pane(tab.layout.active())
                    .and_then(|pane| pane.cwd.as_deref());
                self.tab_color_rules
                    .resolve(&base_tab_colors, &tab.title, cwd, &tab.color_override)
            })
            .collect();
        let indicator = self.chrome.tab_indicator;
        paint_tab_bar(
            canvas,
            colors,
            &mut self.ui_tabs,
            bar,
            skin,
            scale,
            &tab_titles,
            active,
            tab_width_config,
            tabs_config,
            &tab_colors,
            indicator,
        );
    }
}
