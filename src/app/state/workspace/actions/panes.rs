// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane resize, divider drag, per-pane zoom and saved layout actions.

use crate::app::state::AppState;
use crate::app::state::app_state::grid_for;
use crate::error::WindowError;
use crate::panes::PaneId;
use crate::workspace::layout::PaneShape;
use crate::workspace::panes::Direction;

impl AppState {
    pub(super) fn ws_resize_pane(&mut self, direction: Direction) -> Result<(), WindowError> {
        let (axis, sign) = direction.target();
        let step = self.config.panes.keyboard_step.max(0.01);
        let tab = self.active_tab_mut();
        let active = tab.layout.active();
        if tab.layout.resize_along(active, axis, sign * step).is_ok() {
            self.ws_resync_active_tab()?;
        }
        Ok(())
    }

    pub(super) fn ws_toggle_pane_zoom(&mut self) -> Result<(), WindowError> {
        if !self.config.panes.per_pane_zoom {
            return Ok(());
        }
        let tab = self.active_tab_mut();
        let _ = tab.layout.toggle_zoom();
        tab.mark_all_dirty();
        self.invalidate_search();
        self.dirty = true;
        Ok(())
    }

    pub(super) fn ws_save_layout(&mut self) -> Result<(), WindowError> {
        let max_panes = self.config.panes.max_panes_per_tab;
        let tab = self.active_tab();
        let Some(shape) = PaneShape::from_layout(&tab.layout, max_panes) else {
            self.ws_notify("layout too large to save");
            return Ok(());
        };
        let name = tab
            .manual_title
            .clone()
            .unwrap_or_else(|| tab.title.clone());
        if self.workspace.saved_layouts.save(&name, shape) {
            self.ws_notify(format!("saved layout {name}"));
        } else {
            self.ws_notify("could not save layout");
        }
        Ok(())
    }

    pub(super) fn ws_cycle_saved_layout(&mut self) -> Result<(), WindowError> {
        let Some(shape) = self.workspace.saved_layouts.next_layout().cloned() else {
            self.ws_notify("no saved layouts");
            return Ok(());
        };
        let panes: Vec<PaneId> = self.active_tab().layout.panes().collect();
        let Some(layout) = shape.to_layout(&panes) else {
            self.ws_notify("saved layout pane count does not match");
            return Ok(());
        };
        self.active_tab_mut().layout = layout;
        self.ws_resync_active_tab()?;
        self.ws_notify("applied saved layout");
        Ok(())
    }

    pub(super) fn ws_resync_active_tab(&mut self) -> Result<(), WindowError> {
        let size = self.window.inner_size();
        let metrics = self.metrics;
        let chrome = self.chrome.clone();
        let content = chrome.content_rect(size.width, size.height);
        let tab = self.active_tab_mut();
        let active = tab.layout.active();
        for (id, rect) in tab.layout.rects(content.width, content.height) {
            let inner = chrome.pane_inner_rect(rect, id == active);
            let (cols, rows) = grid_for(metrics, inner.width, inner.height);
            if let Some(session) = tab.sessions.get_mut(&id) {
                session.resize(cols, rows)?;
            }
        }
        tab.mark_all_dirty();
        self.invalidate_search();
        self.touch_activity();
        self.dirty = true;
        Ok(())
    }
}
