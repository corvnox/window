// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard routing for workspace modals: confirm, rename, quick selector and
//! copy mode.

use winit::event::KeyEvent;
use winit::keyboard::ModifiersState;

use crate::app::state::AppState;
use crate::error::WindowError;

pub(super) fn handle(
    state: &mut AppState,
    event: &KeyEvent,
    modifiers: ModifiersState,
) -> Result<bool, WindowError> {
    if state.ws_confirm_open() {
        return state.ws_handle_confirm_key(&event.logical_key);
    }
    if state.ws_notifications_visible() {
        if matches!(
            &event.logical_key,
            winit::keyboard::Key::Named(winit::keyboard::NamedKey::Enter)
                | winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape)
        ) {
            state.ws_close_notifications();
        }
        return Ok(true);
    }
    if state.handle_rename_key(&event.logical_key, event.text.as_deref()) {
        return Ok(true);
    }
    if state.handle_quick_selector_key(&event.logical_key) {
        return Ok(true);
    }
    state.handle_copy_mode_key(&event.logical_key, modifiers)
}
