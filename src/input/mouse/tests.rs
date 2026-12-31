// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use corvnox_input::{MouseButton as TerminalButton, MouseEventKind};
use corvnox_render::CellMetrics;
use corvnox_types::{CellPos, Modifiers};
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton};
use winit::keyboard::ModifiersState;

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
