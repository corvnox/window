// SPDX-License-Identifier: GPL-3.0-or-later

//! Physical-key fallback bindings for zoom and pane focus.

use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};

use super::super::actions::Action;
use super::modifiers::ctrl_shift;

pub(super) fn resolve_physical(physical: PhysicalKey, mods: ModifiersState) -> Option<Action> {
    if !ctrl_shift(mods) {
        return None;
    }
    let PhysicalKey::Code(code) = physical else {
        return None;
    };
    match code {
        KeyCode::Equal | KeyCode::NumpadAdd => Some(Action::ZoomIn),
        KeyCode::Minus | KeyCode::NumpadSubtract => Some(Action::ZoomOut),
        KeyCode::Digit0 | KeyCode::Numpad0 => Some(Action::ZoomReset),
        KeyCode::BracketLeft => Some(Action::FocusPreviousPane),
        KeyCode::BracketRight => Some(Action::FocusNextPane),
        KeyCode::KeyP => Some(Action::TogglePalette),
        KeyCode::Comma => Some(Action::OpenSettings),
        _ => None,
    }
}
