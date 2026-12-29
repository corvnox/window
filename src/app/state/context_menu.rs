// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu state and clipboard shortcut preferences for the active pane.
//!
//! Adapted from the `lnn882700-code` window contribution.

use corvnox_kernel::MouseMode;
use corvnox_types::CellPos;
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton};

use crate::error::WindowError;
use crate::input::Action;
use crate::ui::{ContextMenu, ContextMenuAction};

use super::AppState;

/// Open context-menu anchor and hovered item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ContextMenuState {
    pub(super) anchor: PhysicalPosition<f64>,
    pub(super) hovered: Option<ContextMenuAction>,
}

impl AppState {
    /// Whether the terminal context menu is currently open.
    #[must_use]
    pub(crate) const fn context_menu_open(&self) -> bool {
        self.context_menu.is_some()
    }

    /// Closes the context menu, marking the chrome dirty when it was open.
    pub(crate) fn close_context_menu(&mut self) -> bool {
        if self.context_menu.take().is_some() {
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub(super) fn cancel_context_menu(&mut self) {
        let _ = self.close_context_menu();
    }

    /// Updates hover state while the menu is open; consumes motion while open.
    pub(crate) fn update_context_menu_hover(&mut self, position: PhysicalPosition<f64>) -> bool {
        let Some(state) = self.context_menu else {
            return false;
        };
        let Some(menu) = self.context_menu_model() else {
            self.close_context_menu();
            return true;
        };
        let hovered = menu.action_at(position.x, position.y);
        if hovered != state.hovered {
            self.context_menu = Some(ContextMenuState { hovered, ..state });
            self.dirty = true;
        }
        true
    }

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

    pub(super) fn context_menu_model(&mut self) -> Option<ContextMenu> {
        let state = self.context_menu?;
        let size = self.window.inner_size();
        let copy_enabled = {
            let tab = self.active_tab();
            let active = tab.layout.active();
            tab.selection_for(active).normalized().is_some()
        };
        ContextMenu::new(
            state.anchor.x,
            state.anchor.y,
            size.width,
            size.height,
            &mut self.ui_small,
            copy_enabled,
            self.scale,
        )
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

    fn run_context_menu_action(&mut self, action: ContextMenuAction) -> Result<(), WindowError> {
        match action {
            ContextMenuAction::Copy => self.apply_action(Action::CopyScreen)?,
            ContextMenuAction::Paste => self.apply_action(Action::PasteClipboard)?,
            ContextMenuAction::SelectScreen => self.select_screen()?,
            ContextMenuAction::FindHistory => self.apply_action(Action::FindHistory)?,
        }
        self.touch_activity();
        Ok(())
    }

    fn select_screen(&mut self) -> Result<(), WindowError> {
        self.cancel_scrollbar_drag();
        let (rows, cols) = {
            let tab = self.active_tab();
            let active = tab.layout.active();
            let session = tab
                .sessions
                .get(&active)
                .ok_or_else(|| WindowError::Session(format!("missing pane {active}")))?;
            let size = session.pane().screen().size();
            (size.rows, size.cols)
        };
        if rows == 0 || cols == 0 {
            self.active_tab_mut().clear_selection();
            self.dirty = true;
            return Ok(());
        }
        {
            let tab = self.active_tab_mut();
            let active = tab.layout.active();
            tab.selection_pane = active;
            tab.selection.begin(CellPos::new(0, 0));
            tab.selection
                .update(CellPos::new(rows.saturating_sub(1), cols.saturating_sub(1)));
            tab.selection.finish();
            tab.mark_dirty(active);
        }
        self.dirty = true;
        self.touch_activity();
        if self.config.clipboard.copy_on_select
            && let Err(error) = self.copy_screen()
        {
            eprintln!("window: copy-on-select failed: {error}");
        }
        Ok(())
    }

    fn active_mouse_reporting(&self) -> bool {
        let tab = self.active_tab();
        let active = tab.layout.active();
        tab.sessions.get(&active).is_some_and(|session| {
            !matches!(
                session.pane().terminal().modes().mouse_mode(),
                MouseMode::Off
            )
        })
    }
}
