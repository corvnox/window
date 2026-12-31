// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared tab strip geometry matching the painted tab bar.

use winit::dpi::PhysicalPosition;

use crate::app::state::AppState;
use crate::ui::{TabBarGeometry, TabBarLayoutSpec, layout_tab_bar};

impl AppState {
    /// Shared tab strip geometry matching what `paint_tab_bar` draws.
    pub(crate) fn tab_bar_geometry(&self) -> Option<TabBarGeometry> {
        if self.chrome.tab_bar_height == 0 {
            return None;
        }
        let size = self.window.inner_size();
        let bar = self.chrome.tab_bar_rect(size.width, size.height);
        if bar.width == 0 || bar.height == 0 {
            return None;
        }
        Some(layout_tab_bar(&TabBarLayoutSpec {
            bar,
            count: self.tabs.len(),
            active: self.active,
            max_tab_width: self.config.ui.tab_width,
            tabs: self.config.ui.tabs.clone(),
            tab_spec: self.chrome.skin.tabs,
            indicator_override: self.chrome.tab_indicator,
            scale: self.scale as f32,
            font_height: self.ui_tabs.height(),
        }))
    }

    /// Whether `position` lies on the tab strip rectangle.
    #[must_use]
    pub(crate) fn tab_bar_contains(&self, position: PhysicalPosition<f64>) -> bool {
        if self.chrome.tab_bar_height == 0 {
            return false;
        }
        let size = self.window.inner_size();
        self.chrome
            .tab_bar_rect(size.width, size.height)
            .contains_point(position.x, position.y)
    }
}
