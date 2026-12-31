// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane backdrop and scrollbar painting stage.

use crate::app::state::AppState;
use crate::app::state::render::PaneItem;
use crate::ui::{Canvas, ChromeGeometry, Color};

use super::super::palette::Palette;
use super::super::panes::paint_panes;

impl AppState {
    pub(super) fn paint_panes_stage(
        &mut self,
        canvas: &mut Canvas,
        colors: &Palette,
        panes: &[PaneItem],
        scale: f32,
        base_bg: Color,
        chrome: &ChromeGeometry,
    ) {
        let scrollbar = self.active_scrollbar();
        let scrollbar_dragging = self.scrollbar_dragging();
        paint_panes(canvas, colors, panes, scale, base_bg, chrome);
        if let Some(scrollbar) = scrollbar {
            scrollbar.paint(canvas, base_bg, colors.accent, scrollbar_dragging);
        }
    }
}
