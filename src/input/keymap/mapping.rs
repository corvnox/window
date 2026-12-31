// SPDX-License-Identifier: GPL-3.0-or-later

//! Winit key press mapping to Corvnox key events.

use corvnox_input::{KeyCode, KeyEvent};
use corvnox_types::Modifiers;
use winit::event::ElementState;
use winit::keyboard::{Key, ModifiersState, PhysicalKey};

use super::named::named_key;

/// Converts winit modifiers to Corvnox modifiers.
#[must_use]
pub fn modifiers(state: ModifiersState) -> Modifiers {
    let mut out = Modifiers::empty();
    if state.shift_key() {
        out.insert(Modifiers::SHIFT);
    }
    if state.alt_key() {
        out.insert(Modifiers::ALT);
    }
    if state.control_key() {
        out.insert(Modifiers::CTRL);
    }
    if state.super_key() {
        out.insert(Modifiers::SUPER);
    }
    out
}

/// Maps a winit key press/repeat into a Corvnox key event; releases are ignored.
#[must_use]
pub fn map_key_event(
    physical: PhysicalKey,
    logical: &Key,
    text: Option<&str>,
    state: ElementState,
    mods: ModifiersState,
) -> Option<KeyEvent> {
    if state != ElementState::Pressed {
        return None;
    }
    let modifiers = modifiers(mods);
    let mut code = match logical {
        Key::Named(named) => named_key(*named)?,
        Key::Character(chars) => KeyCode::Char(chars.chars().next()?),
        Key::Dead(_) | Key::Unidentified(_) => return None,
    };
    if let PhysicalKey::Code(key) = physical {
        use winit::keyboard::KeyCode as W;
        if key == W::Tab && modifiers.contains(Modifiers::SHIFT) {
            code = KeyCode::BackTab;
        } else if key == W::NumpadEnter {
            code = KeyCode::Enter;
        }
    }
    let mut event = KeyEvent::new(code, modifiers);
    if let Some(text) = text.filter(|value| !value.is_empty()) {
        event.text = Some(text.to_owned());
    }
    Some(event)
}
