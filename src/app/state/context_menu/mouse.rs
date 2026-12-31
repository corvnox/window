// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu mouse routing and right-click paste preferences.

use winit::event::{ElementState, MouseButton};

use crate::app::state::AppState;
use crate::error::WindowError;

use super::state::ContextMenuState;

impl AppState {
    /// Handles mouse input for the context menu and right-click preferences.
    ///
    /// Right click opens the menu, or pastes directly when
    /// `[clipboard].right_click_paste` is enabled. Both paths respect terminal
    /// mouse reporting and paste protection.
    pub(crate) fn handle_context_menu_mouse(
        &mut self,
        button: MouseButton,
        state: ElementState,
    ) -> Result<bool, WindowError> {
        if self.context_menu.is_some() {
            let Some(menu) = self.context_menu_model() else {
                self.close_context_menu();
                return Ok(true);
            };
            match (button, state) {
                (MouseButton::Left, ElementState::Pressed) => {
                    let cursor = self.cursor;
                    if let Some(action) = menu.action_at(cursor.x, cursor.y) {
                        self.close_context_menu();
                        self.run_context_menu_action(action)?;
                    } else if !menu.contains(cursor.x, cursor.y) {
                        self.close_context_menu();
                    }
                }
                (MouseButton::Right, ElementState::Pressed) => {
                    self.close_context_menu();
                    self.open_context_menu();
                }
                (_, ElementState::Pressed) => {
                    self.close_context_menu();
                }
                (_, ElementState::Released) => {}
            }
            return Ok(true);
        }
        if button != MouseButton::Right || state != ElementState::Pressed {
            return Ok(false);
        }
        if self.active_mouse_reporting() {
            return Ok(false);
        }
        if self.config.clipboard.right_click_paste {
            self.menu_open = None;
            self.paste_clipboard()?;
            self.touch_activity();
            return Ok(true);
        }
        self.open_context_menu();
        Ok(true)
    }

    fn open_context_menu(&mut self) {
        self.menu_open = None;
        self.cancel_scrollbar_drag();
        self.context_menu = Some(ContextMenuState {
            anchor: self.cursor,
            hovered: None,
        });
        if self.context_menu_model().is_none() {
            self.context_menu = None;
            return;
        }
        self.dirty = true;
        self.touch_activity();
    }
}
