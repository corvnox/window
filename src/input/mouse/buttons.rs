// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse button and cursor movement mapping.

use corvnox_input::{MouseButton as TerminalButton, MouseEvent, MouseEventKind};
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton};
use winit::keyboard::ModifiersState;

use super::super::keymap::modifiers as map_modifiers;
use super::grid::MouseGrid;

fn map_button(button: MouseButton) -> Option<TerminalButton> {
    match button {
        MouseButton::Left => Some(TerminalButton::Left),
        MouseButton::Middle => Some(TerminalButton::Middle),
        MouseButton::Right => Some(TerminalButton::Right),
        MouseButton::Back | MouseButton::Forward | MouseButton::Other(_) => None,
    }
}

/// Maps a winit mouse button event into a terminal press or release event.
///
/// Unsupported buttons (Back, Forward, Other) return `None`.
#[must_use]
pub fn map_mouse_input(
    state: ElementState,
    button: MouseButton,
    modifiers: ModifiersState,
    position: PhysicalPosition<f64>,
    grid: MouseGrid,
) -> Option<MouseEvent> {
    let button = map_button(button)?;
    let kind = match state {
        ElementState::Pressed => MouseEventKind::Press,
        ElementState::Released => MouseEventKind::Release,
    };
    let (position, pixel) = grid.locate(position);
    Some(MouseEvent {
        kind,
        button,
        position,
        pixel: Some(pixel),
        modifiers: map_modifiers(modifiers),
    })
}

/// Maps cursor movement into a terminal motion event with no button held.
#[must_use]
pub fn map_cursor_moved(
    position: PhysicalPosition<f64>,
    modifiers: ModifiersState,
    grid: MouseGrid,
) -> MouseEvent {
    let (position, pixel) = grid.locate(position);
    MouseEvent {
        kind: MouseEventKind::Motion,
        button: TerminalButton::None,
        position,
        pixel: Some(pixel),
        modifiers: map_modifiers(modifiers),
    }
}
