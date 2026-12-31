// SPDX-License-Identifier: GPL-3.0-or-later

//! Pointer-to-pane and grid geometry helpers.

use winit::dpi::PhysicalPosition;

use crate::input::MouseGrid;

use super::state::AppState;

pub(super) fn mouse_grid(state: &AppState) -> MouseGrid {
    let (cols, rows) = state.grid_size();
    MouseGrid::new(state.metrics(), cols, rows)
}

pub(super) fn pane_local_position(
    state: &AppState,
    position: PhysicalPosition<f64>,
) -> PhysicalPosition<f64> {
    match state.active_pane_inner_rect() {
        Some(rect) => PhysicalPosition::new(
            position.x - f64::from(rect.x),
            position.y - f64::from(rect.y),
        ),
        None => position,
    }
}

pub(super) fn pointer_in_active_pane(state: &AppState, position: PhysicalPosition<f64>) -> bool {
    state
        .active_pane_inner_rect()
        .is_some_and(|rect| rect.contains_point(position.x, position.y))
}
