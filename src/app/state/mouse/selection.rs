// SPDX-License-Identifier: GPL-3.0-or-later

//! Drag selection transition classification for mouse events.

use corvnox_input::{MouseButton as TerminalButton, MouseEvent, MouseEventKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SelectionTransition {
    Begin,
    Update,
    Finish,
    Clear,
}

pub(super) fn selection_transition(
    event: &MouseEvent,
    inside_active_pane: bool,
    dragging: bool,
) -> Option<SelectionTransition> {
    let left = event.button == TerminalButton::Left;
    match event.kind {
        MouseEventKind::Press if left && inside_active_pane => Some(SelectionTransition::Begin),
        MouseEventKind::Press if left => Some(SelectionTransition::Clear),
        MouseEventKind::Release if left && dragging => Some(SelectionTransition::Finish),
        MouseEventKind::Motion if dragging => Some(SelectionTransition::Update),
        _ => None,
    }
}
