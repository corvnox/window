// SPDX-License-Identifier: GPL-3.0-or-later

//! Scroll wheel routing between search, viewport history and mouse reporting.

use winit::event::MouseScrollDelta;
use winit::event_loop::ActiveEventLoop;

use crate::input::{map_mouse_wheel, vertical_wheel_lines};

use super::super::geometry::{mouse_grid, pane_local_position, pointer_in_active_pane};
use super::state::Application;

impl Application {
    pub(super) fn on_mouse_wheel(&mut self, event_loop: &ActiveEventLoop, delta: MouseScrollDelta) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        let position = state.cursor();
        if state.search_open() {
            let lines = vertical_wheel_lines(&delta);
            if pointer_in_active_pane(state, position)
                && lines != 0.0
                && lines.is_finite()
                && let Err(error) = state.scroll_viewport_delta(lines)
            {
                self.fail(event_loop, error);
            }
            // Search owns input; never forward wheel events to the PTY.
            return;
        }
        if state.context_menu_open() {
            state.close_context_menu();
            return;
        }
        if state.overlay_open()
            || state.titlebar_contains(position)
            || state.menu_bar_contains(position)
        {
            return;
        }
        let local = pane_local_position(state, position);
        let inside = pointer_in_active_pane(state, position);
        let lines = vertical_wheel_lines(&delta);
        if lines != 0.0 && lines.is_finite() {
            match state.scroll_viewport_delta(lines) {
                Ok(true) => return,
                Ok(false) => {}
                Err(error) => {
                    self.fail(event_loop, error);
                    return;
                }
            }
        }
        let grid = mouse_grid(state);
        let events = map_mouse_wheel(delta, self.modifiers, local, grid);
        for event in events {
            if let Err(error) = state.route_mouse(&event, inside) {
                self.fail(event_loop, error);
                return;
            }
        }
    }
}
