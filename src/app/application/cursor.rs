// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor movement routing across chrome, menus and the active pane.

use winit::dpi::PhysicalPosition;
use winit::event_loop::ActiveEventLoop;

use crate::input::map_cursor_moved;

use super::super::geometry::{mouse_grid, pane_local_position, pointer_in_active_pane};
use super::state::Application;

impl Application {
    pub(super) fn on_cursor_moved(
        &mut self,
        event_loop: &ActiveEventLoop,
        position: PhysicalPosition<f64>,
    ) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        state.set_cursor(position);
        match state.ws_update_divider_drag(position) {
            Ok(true) => return,
            Ok(false) => {}
            Err(error) => {
                self.fail(event_loop, error);
                return;
            }
        }
        state.ws_update_link_hover(pointer_in_active_pane(state, position));
        if state.update_context_menu_hover(position) {
            return;
        }
        if state.drag_scrollbar(position) {
            return;
        }
        if state.menu_is_open() {
            state.dirty = true;
            return;
        }
        state.update_titlebar_hover(position);
        if state.overlay_open()
            || state.titlebar_contains(position)
            || state.menu_bar_contains(position)
            || state.tab_bar_contains(position)
        {
            return;
        }
        let local = pane_local_position(state, position);
        let inside = pointer_in_active_pane(state, position);
        let grid = mouse_grid(state);
        let event = map_cursor_moved(local, self.modifiers, grid);
        if let Err(error) = state.route_mouse(&event, inside) {
            self.fail(event_loop, error);
        }
    }
}
