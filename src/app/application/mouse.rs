// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse button routing across menus, chrome and the active pane.

use winit::event::{ElementState, MouseButton};
use winit::event_loop::ActiveEventLoop;

use crate::input::map_mouse_input;

use super::super::geometry::{mouse_grid, pane_local_position, pointer_in_active_pane};
use super::state::Application;

impl Application {
    pub(super) fn on_mouse_input(
        &mut self,
        event_loop: &ActiveEventLoop,
        button_state: ElementState,
        button: MouseButton,
    ) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        if state.search_open() {
            if let Err(error) = state.handle_search_mouse(button, button_state) {
                self.fail(event_loop, error);
            }
            return;
        }
        if state.overlay_open() {
            return;
        }
        if state.context_menu_open() {
            match state.handle_context_menu_mouse(button, button_state) {
                Ok(true) => return,
                Ok(false) => {}
                Err(error) => {
                    self.fail(event_loop, error);
                    return;
                }
            }
        }
        match state.handle_menu_mouse(button, button_state) {
            Ok(true) => return,
            Ok(false) => {}
            Err(error) => {
                self.fail(event_loop, error);
                return;
            }
        }
        if state.handle_titlebar_mouse(button, button_state) {
            return;
        }
        match state.handle_tab_bar_mouse(button, button_state) {
            Ok(true) => return,
            Ok(false) => {}
            Err(error) => {
                self.fail(event_loop, error);
                return;
            }
        }
        if state.handle_scrollbar_mouse(button, button_state) {
            return;
        }
        match state.ws_handle_divider_mouse(button, button_state) {
            Ok(true) => return,
            Ok(false) => {}
            Err(error) => {
                self.fail(event_loop, error);
                return;
            }
        }
        match state.handle_context_menu_mouse(button, button_state) {
            Ok(true) => return,
            Ok(false) => {}
            Err(error) => {
                self.fail(event_loop, error);
                return;
            }
        }
        let position = state.cursor();
        let local = pane_local_position(state, position);
        let inside = pointer_in_active_pane(state, position);
        let grid = mouse_grid(state);
        if let Some(event) = map_mouse_input(button_state, button, self.modifiers, local, grid)
            && let Err(error) = state.route_mouse(&event, inside)
        {
            self.fail(event_loop, error);
        }
    }
}
