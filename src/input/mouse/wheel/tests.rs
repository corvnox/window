// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::grid::MouseGrid;
use super::*;
use corvnox_input::{MouseButton as TerminalButton, MouseEventKind};
use corvnox_render::CellMetrics;
use corvnox_types::CellPos;
use winit::dpi::PhysicalPosition;
use winit::event::MouseScrollDelta;
use winit::keyboard::ModifiersState;

fn grid() -> MouseGrid {
    let metrics = CellMetrics::new(8, 16, 4).expect("metrics");
    MouseGrid::new(metrics, 80, 24)
}

fn pos(x: f64, y: f64) -> PhysicalPosition<f64> {
    PhysicalPosition::new(x, y)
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
