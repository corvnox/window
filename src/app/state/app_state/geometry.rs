// SPDX-License-Identifier: GPL-3.0-or-later

//! Active pane geometry, resize propagation and grid sizing.

use corvnox_render::CellMetrics;

use crate::app::state::AppState;
use crate::app::state::Tab;
use crate::error::WindowError;
use crate::panes::Rect;
use crate::ui::ChromeGeometry;

impl AppState {
    /// Inner terminal rectangle of the active pane in window pixels.
    #[must_use]
    pub fn active_pane_inner_rect(&self) -> Option<Rect> {
        let size = self.window.inner_size();
        let content = self.chrome.content_rect(size.width, size.height);
        let tab = self.active_tab();
        let active = tab.layout.active();
        let rects = tab.layout.visible_rects(content.width, content.height);
        let (_, layout_rect) = rects.iter().find(|(id, _)| *id == active)?;
        let outer = Rect::new(
            layout_rect.x.saturating_add(content.x),
            layout_rect.y.saturating_add(content.y),
            layout_rect.width,
            layout_rect.height,
        );
        Some(self.chrome.pane_inner_rect(outer, true))
    }

    pub(crate) fn resize_all(&mut self, width: u32, height: u32) -> Result<(), WindowError> {
        self.invalidate_search();
        self.gpu.resize(width, height);
        self.workspace.on_resize(width, height, &self.config);
        let metrics = self.metrics;
        let chrome = self.chrome.clone();
        let content = chrome.content_rect(width, height);
        for tab in &mut self.tabs {
            resize_tab(tab, metrics, &chrome, content.width, content.height)?;
        }
        self.touch_activity();
        self.dirty = true;
        Ok(())
    }

    /// Handles window resize for PTY, kernel, and swapchain.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), WindowError> {
        self.resize_all(width, height)
    }
}

pub(crate) fn grid_for(metrics: CellMetrics, width: u32, height: u32) -> (u16, u16) {
    let pad = metrics.padding().saturating_mul(2);
    let cols = (width.saturating_sub(pad) / metrics.cell_width()).max(1);
    let rows = (height.saturating_sub(pad) / metrics.cell_height()).max(1);
    (
        cols.min(u16::MAX as u32) as u16,
        rows.min(u16::MAX as u32) as u16,
    )
}

fn resize_tab(
    tab: &mut Tab,
    metrics: CellMetrics,
    chrome: &ChromeGeometry,
    width: u32,
    height: u32,
) -> Result<(), WindowError> {
    tab.clear_selection();
    let active = tab.layout.active();
    for (id, rect) in tab.layout.rects(width, height) {
        let inner = chrome.pane_inner_rect(rect, id == active);
        let (cols, rows) = grid_for(metrics, inner.width, inner.height);
        if let Some(session) = tab.sessions.get_mut(&id) {
            session.resize(cols, rows)?;
        }
    }
    tab.mark_all_dirty();
    Ok(())
}
