// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::{KeyCode, KeyEvent, KeyEventKind};
use corvnox_types::Modifiers;
use winit::event::{ElementState, KeyEvent as NativeKeyEvent};
use winit::keyboard::{Key, ModifiersState, NamedKey};

fn modifiers(state: ModifiersState) -> Modifiers {
    let mut result = Modifiers::empty();

    if state.contains(ModifiersState::SHIFT) {
        result.insert(Modifiers::SHIFT);
    }
    if state.contains(ModifiersState::CONTROL) {
        result.insert(Modifiers::CTRL);
    }
    if state.contains(ModifiersState::ALT) {
        result.insert(Modifiers::ALT);
    }
    if state.contains(ModifiersState::SUPER) {
        result.insert(Modifiers::SUPER);
    }

    result
}

pub(crate) fn translate(native: &NativeKeyEvent, state: ModifiersState) -> Option<KeyEvent> {
    let code = match &native.logical_key {
        Key::Character(text) => KeyCode::Char(text.chars().next()?),

        Key::Named(key) => match key {
            NamedKey::Enter => KeyCode::Enter,
            NamedKey::Backspace => KeyCode::Backspace,
            NamedKey::Tab => KeyCode::Tab,
            NamedKey::Escape => KeyCode::Escape,
            NamedKey::Space => KeyCode::Char(' '),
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
        },

        _ => return None,
    };

    let mut event = KeyEvent::new(code, modifiers(state));

    event.kind = match native.state {
        ElementState::Released => KeyEventKind::Release,
        ElementState::Pressed if native.repeat => KeyEventKind::Repeat,
        ElementState::Pressed => KeyEventKind::Press,
    };

    if native.state == ElementState::Pressed
        && matches!(code, KeyCode::Char(_))
        && !state.intersects(ModifiersState::CONTROL | ModifiersState::ALT | ModifiersState::SUPER)
    {
        event.text = key_text(native.text.as_deref());
    }

    Some(event)
}

fn key_text(text: Option<&str>) -> Option<String> {
    text.filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

pub(crate) fn accept_native(state: ElementState, synthetic: bool) -> bool {
    !(synthetic && state == ElementState::Pressed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_text_does_not_override_character() {
        assert_eq!(key_text(Some("")), None);
        assert_eq!(key_text(None), None);
        assert_eq!(key_text(Some("4")), Some("4".into()));
    }

    #[test]
    fn synthetic_presses_are_ignored() {
        assert!(!accept_native(ElementState::Pressed, true));
        assert!(accept_native(ElementState::Pressed, false));
        assert!(accept_native(ElementState::Released, true));
        assert!(accept_native(ElementState::Released, false));
    }
}
