// SPDX-License-Identifier: GPL-3.0-or-later

//! Selection transition classification tests.

use corvnox_input::{MouseButton as TerminalButton, MouseEvent, MouseEventKind};
use corvnox_types::{CellPos, Modifiers};

use super::selection::{SelectionTransition, selection_transition};

fn mouse(kind: MouseEventKind, button: TerminalButton) -> MouseEvent {
    MouseEvent::new(kind, button, CellPos::new(1, 2), Modifiers::empty())
}

#[test]
fn selection_transition_tracks_left_drag_only() {
    let left = TerminalButton::Left;
    let press = mouse(MouseEventKind::Press, left);
    let release = mouse(MouseEventKind::Release, left);
    let motion = mouse(MouseEventKind::Motion, TerminalButton::None);
    assert_eq!(
        selection_transition(&press, true, false),
        Some(SelectionTransition::Begin)
    );
    assert_eq!(
        selection_transition(&press, false, false),
        Some(SelectionTransition::Clear)
    );
    assert_eq!(selection_transition(&release, true, false), None);
    assert_eq!(
        selection_transition(&release, true, true),
        Some(SelectionTransition::Finish)
    );
    assert_eq!(selection_transition(&motion, true, false), None);
    assert_eq!(
        selection_transition(&motion, false, true),
        Some(SelectionTransition::Update)
    );
    let right = mouse(MouseEventKind::Press, TerminalButton::Right);
    assert_eq!(selection_transition(&right, true, false), None);
    let wheel = mouse(MouseEventKind::Press, TerminalButton::WheelUp);
    assert_eq!(selection_transition(&wheel, true, false), None);
}
