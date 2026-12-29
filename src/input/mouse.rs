// SPDX-License-Identifier: GPL-3.0-or-later

//! Winit pointer events mapped to terminal mouse events.

use corvnox_input::{MouseButton as TerminalButton, MouseEvent, MouseEventKind};
use corvnox_render::CellMetrics;
use corvnox_types::{CellPos, Modifiers};
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton, MouseScrollDelta};
use winit::keyboard::ModifiersState;

use super::keymap::modifiers as map_modifiers;

/// Pixel delta that produces one wheel event from a touchpad scroll.
const WHEEL_PIXEL_STEP: f64 = 40.0;
/// Upper bound on wheel events emitted for one scroll delta axis.
const MAX_WHEEL_EVENTS: i32 = 8;

/// Pixel-to-cell geometry for the terminal viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseGrid {
    metrics: CellMetrics,
    cols: usize,
    rows: usize,
}

impl MouseGrid {
    /// Creates a grid from cell metrics and a cell count; zero counts are
    /// normalized to one so lookups always clamp to a valid cell.
    #[must_use]
    pub fn new(metrics: CellMetrics, cols: usize, rows: usize) -> Self {
        Self {
            metrics,
            cols: cols.max(1),
            rows: rows.max(1),
        }
    }

    /// Creates a grid from a window pixel size and cell metrics.
    #[must_use]
    pub fn from_window(metrics: CellMetrics, width: u32, height: u32) -> Self {
        let cols = (width / metrics.cell_width()) as usize;
        let rows = (height / metrics.cell_height()) as usize;
        Self::new(metrics, cols, rows)
    }

    /// Converts a window-relative physical position into a clamped, zero-based
    /// cell position and a pixel position relative to the grid area.
    #[must_use]
    pub fn locate(&self, position: PhysicalPosition<f64>) -> (CellPos, (u32, u32)) {
        let metrics = self.metrics;
        let pad = f64::from(metrics.padding());
        let (cw, ch) = (metrics.cell_width(), metrics.cell_height());
        let x = clamp_axis(position.x - pad, grid_extent(self.cols, cw));
        let y = clamp_axis(position.y - pad, grid_extent(self.rows, ch));
        let col = (x / cw).min((self.cols - 1) as u32) as usize;
        let row = (y / ch).min((self.rows - 1) as u32) as usize;
        (CellPos::new(row, col), (x, y))
    }
}

fn grid_extent(cells: usize, cell_size: u32) -> u32 {
    let extent = cells.saturating_mul(cell_size as usize).saturating_sub(1);
    extent.min(u32::MAX as usize) as u32
}

fn clamp_axis(value: f64, max: u32) -> u32 {
    if !value.is_finite() || value <= 0.0 {
        0
    } else {
        value.floor().min(f64::from(max)) as u32
    }
}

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

fn line_steps(value: f32) -> i32 {
    if !value.is_finite() || value.abs() < 0.5 {
        return 0;
    }
    let steps = value.abs().round().min(MAX_WHEEL_EVENTS as f32) as i32;
    if value > 0.0 { steps } else { -steps }
}

fn pixel_steps(value: f64) -> i32 {
    if !value.is_finite() {
        return 0;
    }
    let magnitude = (value.abs() / WHEEL_PIXEL_STEP).floor();
    if magnitude < 1.0 {
        return 0;
    }
    let steps = magnitude.min(f64::from(MAX_WHEEL_EVENTS)) as i32;
    if value > 0.0 { steps } else { -steps }
}

fn push_steps(
    events: &mut Vec<MouseEvent>,
    steps: i32,
    negative: TerminalButton,
    positive: TerminalButton,
    cell: CellPos,
    pixel: (u32, u32),
    modifiers: Modifiers,
) {
    let button = match steps.cmp(&0) {
        std::cmp::Ordering::Less => negative,
        std::cmp::Ordering::Equal => return,
        std::cmp::Ordering::Greater => positive,
    };
    for _ in 0..steps.unsigned_abs() {
        events.push(MouseEvent {
            kind: MouseEventKind::Press,
            button,
            position: cell,
            pixel: Some(pixel),
            modifiers,
        });
    }
}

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
) -> Vec<MouseEvent> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> MouseGrid {
        let metrics = CellMetrics::new(8, 16, 4).expect("metrics");
        MouseGrid::new(metrics, 80, 24)
    }

    fn pos(x: f64, y: f64) -> PhysicalPosition<f64> {
        PhysicalPosition::new(x, y)
    }

    #[test]
    fn converts_pixels_to_clamped_cells() {
        let g = grid();
        let cases = [
            ((4.0, 4.0), CellPos::new(0, 0), (0, 0)),
            ((11.9, 19.9), CellPos::new(0, 0), (7, 15)),
            ((12.0, 20.0), CellPos::new(1, 1), (8, 16)),
            ((-100.0, f64::NAN), CellPos::new(0, 0), (0, 0)),
            ((1.0e9, 1.0e9), CellPos::new(23, 79), (639, 383)),
        ];
        for ((x, y), cell, pixel) in cases {
            assert_eq!(g.locate(pos(x, y)), (cell, pixel));
        }
        let m = CellMetrics::new(8, 16, 0).expect("metrics");
        let tiny = MouseGrid::from_window(m, 0, 0);
        assert_eq!(tiny.locate(pos(0.0, 0.0)), (CellPos::new(0, 0), (0, 0)));
        let window = MouseGrid::from_window(m, 960, 600);
        let edge = window.locate(pos(960.0, 600.0));
        assert_eq!(edge, (CellPos::new(36, 119), (959, 591)));
    }

    #[test]
    fn maps_buttons_state_and_motion() {
        let g = grid();
        let p = pos(12.0, 20.0);
        let empty = ModifiersState::empty();
        let shift = ModifiersState::CONTROL.union(ModifiersState::SHIFT);
        let press = map_mouse_input(ElementState::Pressed, MouseButton::Left, shift, p, g);
        let press = press.expect("press");
        assert_eq!(press.kind, MouseEventKind::Press);
        assert_eq!(press.button, TerminalButton::Left);
        assert_eq!(press.position, CellPos::new(1, 1));
        assert_eq!(press.pixel, Some((8, 16)));
        assert!(press.modifiers.contains(Modifiers::CTRL));
        assert!(press.modifiers.contains(Modifiers::SHIFT));

        let release = map_mouse_input(ElementState::Released, MouseButton::Middle, empty, p, g);
        let release = release.expect("release");
        assert_eq!(release.kind, MouseEventKind::Release);
        assert_eq!(release.button, TerminalButton::Middle);
        let right = map_mouse_input(ElementState::Pressed, MouseButton::Right, empty, p, g);
        assert_eq!(right.expect("right").button, TerminalButton::Right);
        for button in [
            MouseButton::Back,
            MouseButton::Forward,
            MouseButton::Other(9),
        ] {
            let mapped = map_mouse_input(ElementState::Pressed, button, empty, p, g);
            assert_eq!(mapped, None);
        }
        let motion = map_cursor_moved(p, empty, g);
        assert_eq!(motion.kind, MouseEventKind::Motion);
        assert_eq!(motion.button, TerminalButton::None);
    }

    #[test]
    fn vertical_wheel_lines_preserves_fractions_and_direction() {
        assert_eq!(
            vertical_wheel_lines(&MouseScrollDelta::LineDelta(0.0, -2.0)),
            2.0
        );
        assert_eq!(
            vertical_wheel_lines(&MouseScrollDelta::PixelDelta(pos(0.0, 80.0))),
            -2.0
        );
        assert_eq!(
            vertical_wheel_lines(&MouseScrollDelta::PixelDelta(pos(0.0, -10.0))),
            0.25
        );
        assert_eq!(
            vertical_wheel_lines(&MouseScrollDelta::LineDelta(0.0, f32::NAN)),
            0.0
        );
    }

    #[test]
    fn maps_line_and_pixel_wheel_deltas() {
        let g = grid();
        let p = pos(12.0, 20.0);
        let empty = ModifiersState::empty();
        let wheel = |delta| map_mouse_wheel(delta, empty, p, g);
        let up = wheel(MouseScrollDelta::LineDelta(0.0, -1.0));
        assert_eq!(up.len(), 1);
        assert_eq!(up[0].kind, MouseEventKind::Press);
        assert_eq!(up[0].button, TerminalButton::WheelUp);
        assert_eq!(up[0].position, CellPos::new(1, 1));

        let right = wheel(MouseScrollDelta::LineDelta(2.0, 0.0));
        assert_eq!(right.len(), 2);
        assert!(right.iter().all(|e| e.button == TerminalButton::WheelRight));
        let down = wheel(MouseScrollDelta::PixelDelta(pos(-10.0, 80.0)));
        assert_eq!(down.len(), 2);
        assert!(down.iter().all(|e| e.button == TerminalButton::WheelDown));
        let left = wheel(MouseScrollDelta::PixelDelta(pos(-50.0, 10.0)));
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].button, TerminalButton::WheelLeft);
        assert!(wheel(MouseScrollDelta::PixelDelta(pos(10.0, 10.0))).is_empty());
        assert_eq!(wheel(MouseScrollDelta::LineDelta(0.0, 100.0)).len(), 8);
    }
}
