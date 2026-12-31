// SPDX-License-Identifier: GPL-3.0-or-later

//! Wheel event mapping and logical scroll line conversion.

use corvnox_input::MouseButton as TerminalButton;
use winit::dpi::PhysicalPosition;
use winit::event::MouseScrollDelta;
use winit::keyboard::ModifiersState;

use super::super::super::keymap::modifiers as map_modifiers;
use super::super::grid::MouseGrid;
use super::steps::{WHEEL_PIXEL_STEP, line_steps, pixel_steps, push_steps};

/// Vertical wheel amount in logical lines: positive scrolls toward history.
///
/// Pixel deltas keep their fractional value so touchpad scrolling can
/// accumulate across events; line deltas map directly.
#[must_use]
pub(crate) fn vertical_wheel_lines(delta: &MouseScrollDelta) -> f64 {
    match delta {
        MouseScrollDelta::LineDelta(_, y) if y.is_finite() => -f64::from(*y),
        MouseScrollDelta::PixelDelta(position) if position.y.is_finite() => {
            -position.y / WHEEL_PIXEL_STEP
        }
        _ => 0.0,
    }
}

/// Maps a winit scroll delta into terminal wheel press events.
///
/// Positive deltas scroll right/down and negative deltas scroll left/up.
/// Line deltas are rounded to notches; pixel deltas are quantized by
/// `WHEEL_PIXEL_STEP`. Each axis emits at most `MAX_WHEEL_EVENTS` events.
#[must_use]
pub fn map_mouse_wheel(
    delta: MouseScrollDelta,
    modifiers: ModifiersState,
    position: PhysicalPosition<f64>,
    grid: MouseGrid,
) -> Vec<corvnox_input::MouseEvent> {
    let (cell, pixel) = grid.locate(position);
    let modifiers = map_modifiers(modifiers);
    let (steps_x, steps_y) = match delta {
        MouseScrollDelta::LineDelta(x, y) => (line_steps(x), line_steps(y)),
        MouseScrollDelta::PixelDelta(delta) => (pixel_steps(delta.x), pixel_steps(delta.y)),
    };
    let mut events = Vec::new();
    let (left, right) = (TerminalButton::WheelLeft, TerminalButton::WheelRight);
    push_steps(&mut events, steps_x, left, right, cell, pixel, modifiers);
    let (up, down) = (TerminalButton::WheelUp, TerminalButton::WheelDown);
    push_steps(&mut events, steps_y, up, down, cell, pixel, modifiers);
    events
}
