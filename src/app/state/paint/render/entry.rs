// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome canvas composition orchestration.

use crate::app::state::AppState;
use crate::app::state::render::PaneItem;
use crate::ui::{Canvas, Color};

use super::super::palette::theme_palette;

impl AppState {
    pub(crate) fn render_chrome(&mut self, width: u32, height: u32, panes: &[PaneItem]) -> Canvas {
        let colors = theme_palette(self.ui_theme);
        let chrome = self.chrome.clone();
        let skin = chrome.skin.clone();
        let scale = self.scale as f32;
        let base_bg = Color::from_rgb(self.ui_theme.background);
        let mut canvas = Canvas::new(width, height);
        self.paint_panes_stage(&mut canvas, &colors, panes, scale, base_bg, &chrome);
        let menu = self.paint_menu_stage(&mut canvas, width, height, &colors, &skin, scale);
        self.paint_titlebar_stage(&mut canvas, width, &colors, &skin, scale);
        self.paint_tab_stage(&mut canvas, width, height, &colors, &skin, scale);
        self.paint_sidebar_stage(&mut canvas, width, height, &colors, &skin, scale);
        self.paint_status_stage(&mut canvas, width, height, &colors, &skin, scale);
        self.paint_dropdown_stage(&mut canvas, width, height, &colors, &skin, scale, &menu);
        self.paint_overlay_stage(&mut canvas, width, height, &colors, scale);
        self.paint_search_stage(&mut canvas, &colors);
        self.paint_context_stage(&mut canvas, &colors);
        canvas
    }
}
