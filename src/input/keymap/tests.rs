// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use corvnox_input::KeyCode;
use corvnox_types::Modifiers;
use winit::event::ElementState;
use winit::keyboard::{Key, ModifiersState, NamedKey, PhysicalKey};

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
