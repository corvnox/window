// SPDX-License-Identifier: GPL-3.0-or-later

//! Split divider mouse drag handling.

use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton};

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::workspace::panes::{DividerDrag, divider_handles, hit_divider};

impl AppState {
    pub(crate) fn ws_handle_divider_mouse(
        &mut self,
        button: MouseButton,
        state: ElementState,
    ) -> Result<bool, WindowError> {
        if button != MouseButton::Left {
            return Ok(false);
        }
        if state == ElementState::Released {
            if self.workspace.divider_drag.take().is_some() {
                self.dirty = true;
                return Ok(true);
            }
            return Ok(false);
        }
        if self.workspace.divider_drag.is_some() {
            return Ok(true);
        }
        let size = self.window.inner_size();
        let content = self.chrome.content_rect(size.width, size.height);
        let cursor = self.cursor;
        let x = cursor.x - f64::from(content.x);
        let y = cursor.y - f64::from(content.y);
        let hit_px = self.config.panes.divider_hit_px;
        let tab = self.active_tab();
        let handles = divider_handles(&tab.layout, content.width, content.height, hit_px);
        let Some(index) = hit_divider(&handles, x, y) else {
            return Ok(false);
        };
        self.workspace.divider_drag = Some(DividerDrag::from_handle(&handles[index]));
        self.dirty = true;
        Ok(true)
    }

    pub(crate) fn ws_update_divider_drag(
        &mut self,
        position: PhysicalPosition<f64>,
    ) -> Result<bool, WindowError> {
        let Some(drag) = self.workspace.divider_drag.clone() else {
            return Ok(false);
        };
        let size = self.window.inner_size();
        let content = self.chrome.content_rect(size.width, size.height);
        let ratio = drag.ratio_at(
            position.x - f64::from(content.x),
            position.y - f64::from(content.y),
        );
        let tab = self.active_tab_mut();
        if tab.layout.resize(&drag.path, ratio).is_ok() {
            self.ws_resync_active_tab()?;
        }
        Ok(true)
    }
}
