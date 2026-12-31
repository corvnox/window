// SPDX-License-Identifier: GPL-3.0-or-later

//! Menu bar mouse routing for headings and open dropdowns.

use winit::event::{ElementState, MouseButton};

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::ui::{heading_layout, menu_groups};

impl AppState {
    /// Handles a mouse button event on the actionable menu bar and open
    /// dropdown menu.
    ///
    /// Returns `true` when the menu bar/dropdown consumed the event. Left
    /// clicks on headings open or close a dropdown; left clicks on items apply
    /// the mapped host action; clicks elsewhere dismiss an open dropdown.
    pub(crate) fn handle_menu_mouse(
        &mut self,
        button: MouseButton,
        state: ElementState,
    ) -> Result<bool, WindowError> {
        if self.overlays.is_open() {
            return Ok(false);
        }
        if self.chrome.menu_bar_height == 0 {
            self.close_menu();
            return Ok(false);
        }
        let size = self.window.inner_size();
        let bar = self.chrome.menu_bar_rect(size.width, size.height);
        if bar.width == 0 || bar.height == 0 {
            self.close_menu();
            return Ok(false);
        }
        let scale = self.scale as f32;
        let skin = self.chrome.skin.clone();
        let groups = menu_groups(&skin);
        let headings = heading_layout(&mut self.ui_small, bar, &groups, scale);
        let cursor = self.cursor;
        if let Some(open_index) = self.menu_open
            && let Some(consumed) = self.handle_open_dropdown_menu(
                open_index,
                &groups,
                &headings,
                bar,
                button,
                state,
                scale,
                size.width,
                size.height,
            )?
        {
            return Ok(consumed);
        }
        if bar.contains_point(cursor.x, cursor.y) {
            if button == MouseButton::Left && state == ElementState::Pressed {
                if let Some(heading) = headings
                    .iter()
                    .find(|heading| heading.rect.contains_point(cursor.x, cursor.y))
                {
                    self.menu_open = if self.menu_open == Some(heading.index) {
                        None
                    } else {
                        Some(heading.index)
                    };
                } else {
                    self.menu_open = None;
                }
                self.dirty = true;
            }
            return Ok(true);
        }
        if self.menu_open.is_some() {
            if button == MouseButton::Left && state == ElementState::Pressed {
                self.menu_open = None;
                self.dirty = true;
            }
            return Ok(true);
        }
        Ok(false)
    }
}
