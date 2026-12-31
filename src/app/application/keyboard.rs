// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard input routing across menus, overlays, search and the terminal.

use winit::event::{ElementState, KeyEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{Key, NamedKey};

use crate::input::{Action, map_key_event, overlay_key, resolve};

use super::state::Application;

impl Application {
    pub(super) fn on_key_event(&mut self, event_loop: &ActiveEventLoop, event: &KeyEvent) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        if event.state != ElementState::Pressed {
            return;
        }
        if state.context_menu_open() {
            if matches!(&event.logical_key, Key::Named(NamedKey::Escape)) {
                state.close_context_menu();
                return;
            }
            state.close_context_menu();
        }
        if state.menu_is_open() && matches!(&event.logical_key, Key::Named(NamedKey::Escape)) {
            state.close_menu();
            return;
        }
        match super::workspace_keys::handle(state, event, self.modifiers) {
            Ok(true) => return,
            Ok(false) => {}
            Err(error) => {
                self.fail(event_loop, error);
                return;
            }
        }
        if state.search_open() {
            if let Err(error) =
                state.handle_search_key(&event.logical_key, event.text.as_deref(), self.modifiers)
            {
                self.fail(event_loop, error);
            }
            return;
        }
        if state.overlay_open() {
            if let Some(action) = resolve(&event.logical_key, event.physical_key, self.modifiers)
                && matches!(
                    action,
                    Action::TogglePalette | Action::OpenSettings | Action::FindHistory
                )
            {
                if let Err(error) = state.apply_action(action) {
                    self.fail(event_loop, error);
                }
                return;
            }
            if let Some(key) = overlay_key(&event.logical_key, event.text.as_deref())
                && let Err(error) = state.handle_overlay_key(key)
            {
                self.fail(event_loop, error);
            }
            return;
        }
        if !event.repeat {
            let action = state
                .ws_resolve_shortcut(&event.logical_key, self.modifiers)
                .or_else(|| resolve(&event.logical_key, event.physical_key, self.modifiers));
            if let Some(action) = action {
                if let Err(error) = state.apply_action(action) {
                    self.fail(event_loop, error);
                }
                return;
            }
        }
        if let Some(key) = map_key_event(
            event.physical_key,
            &event.logical_key,
            event.text.as_deref(),
            event.state,
            self.modifiers,
        ) && let Err(error) = state.send_key(&key)
        {
            self.fail(event_loop, error);
        }
    }
}
