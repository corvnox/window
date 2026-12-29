// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure winit-to-terminal key mapping with unit tests.

use corvnox_input::{KeyCode, KeyEvent};
use corvnox_types::Modifiers;
use winit::event::ElementState;
use winit::keyboard::{Key, ModifiersState, NamedKey, PhysicalKey};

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

fn named_key(key: NamedKey) -> Option<KeyCode> {
    Some(match key {
        NamedKey::Enter => KeyCode::Enter,
        NamedKey::Tab => KeyCode::Tab,
        NamedKey::Backspace => KeyCode::Backspace,
        NamedKey::Escape => KeyCode::Escape,
        NamedKey::Delete => KeyCode::Delete,
        NamedKey::Insert => KeyCode::Insert,
        NamedKey::Home => KeyCode::Home,
        NamedKey::End => KeyCode::End,
        NamedKey::PageUp => KeyCode::PageUp,
        NamedKey::PageDown => KeyCode::PageDown,
        NamedKey::ArrowUp => KeyCode::Up,
        NamedKey::ArrowDown => KeyCode::Down,
        NamedKey::ArrowLeft => KeyCode::Left,
        NamedKey::ArrowRight => KeyCode::Right,
        NamedKey::Space => KeyCode::Char(' '),
        NamedKey::F1 => KeyCode::F(1),
        NamedKey::F2 => KeyCode::F(2),
        NamedKey::F3 => KeyCode::F(3),
        NamedKey::F4 => KeyCode::F(4),
        NamedKey::F5 => KeyCode::F(5),
        NamedKey::F6 => KeyCode::F(6),
        NamedKey::F7 => KeyCode::F(7),
        NamedKey::F8 => KeyCode::F(8),
        NamedKey::F9 => KeyCode::F(9),
        NamedKey::F10 => KeyCode::F(10),
        NamedKey::F11 => KeyCode::F(11),
        NamedKey::F12 => KeyCode::F(12),
        _ => return None,
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_named_and_character_keys() {
        let mods = ModifiersState::SHIFT;
        let event = map_key_event(
            PhysicalKey::Unidentified(winit::keyboard::NativeKeyCode::Unidentified),
            &Key::Named(NamedKey::Enter),
            None,
            ElementState::Pressed,
            mods,
        )
        .expect("enter");
        assert_eq!(event.code, KeyCode::Enter);
        assert!(event.modifiers.contains(Modifiers::SHIFT));

        let event = map_key_event(
            PhysicalKey::Unidentified(winit::keyboard::NativeKeyCode::Unidentified),
            &Key::Character("a".into()),
            Some("a"),
            ElementState::Pressed,
            ModifiersState::CONTROL,
        )
        .expect("char");
        assert_eq!(event.code, KeyCode::Char('a'));
        assert_eq!(event.text.as_deref(), Some("a"));
        assert!(event.modifiers.contains(Modifiers::CTRL));
    }

    #[test]
    fn ignores_release_and_dead_keys() {
        let mods = ModifiersState::empty();
        assert!(
            map_key_event(
                PhysicalKey::Unidentified(winit::keyboard::NativeKeyCode::Unidentified),
                &Key::Character("a".into()),
                None,
                ElementState::Released,
                mods,
            )
            .is_none()
        );
        assert!(
            map_key_event(
                PhysicalKey::Unidentified(winit::keyboard::NativeKeyCode::Unidentified),
                &Key::Dead(None),
                None,
                ElementState::Pressed,
                mods,
            )
            .is_none()
        );
    }
}
