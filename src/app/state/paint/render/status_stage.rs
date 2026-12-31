// SPDX-License-Identifier: GPL-3.0-or-later

//! Status bar text composition and painting stage.

use corvnox_skins::SkinDefinition;

use crate::app::state::AppState;
use crate::app::state::events::status_details;
use crate::ui::Canvas;

use super::super::palette::Palette;
use super::super::status_bar::paint_status_bar;

impl AppState {
    pub(super) fn paint_status_stage(
        &mut self,
        canvas: &mut Canvas,
        width: u32,
        height: u32,
        colors: &Palette,
        skin: &SkinDefinition,
        scale: f32,
    ) {
        if self.chrome.status_bar_height == 0 {
            return;
        }
        let bar = self.chrome.status_bar_rect(width, height);
        if bar.width == 0 || bar.height == 0 {
            return;
        }
        let active = self.active;
        let tab_titles: Vec<String> = self.tabs.iter().map(|tab| tab.title.clone()).collect();
        let tab_pane_counts: Vec<usize> = self.tabs.iter().map(|tab| tab.sessions.len()).collect();
        let mut details = self
            .tabs
            .get(active)
            .map(|tab| status_details(&tab.events, tab.layout.active()))
            .unwrap_or_default();
        details.extend(self.ws_status_details());
        let (cols, rows) = self.grid_size();
        let pane_suffix = if tab_pane_counts.get(active).copied().unwrap_or(1) == 1 {
            ""
        } else {
            "s"
        };
        let tab_suffix = if tab_titles.len() == 1 { "" } else { "s" };
        let mut text = format!(
            "{cols}×{rows}   •   {}{} pane{pane_suffix}   •   {}{} tab{tab_suffix}   •   {}",
            "",
            tab_pane_counts.get(active).copied().unwrap_or(1),
            "",
            tab_titles.len(),
            skin.label
        );
        for detail in &details {
            text.push_str("   •   ");
            text.push_str(detail);
        }
        paint_status_bar(canvas, colors, &mut self.ui_small, bar, &text, scale);
    }
}
