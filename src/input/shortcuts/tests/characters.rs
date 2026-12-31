// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::resolve;
use super::support::{CTRL_SHIFT, character, unidentified};
use crate::input::Action;
use winit::keyboard::ModifiersState;

#[test]
fn ctrl_shift_character_shortcuts() {
    let cases = [
        ("Q", Action::Quit),
        ("t", Action::NewTab),
        ("W", Action::CloseTab),
        ("c", Action::CopyScreen),
        ("F", Action::FindHistory),
        ("V", Action::PasteClipboard),
        ("d", Action::SplitVertical),
        ("E", Action::SplitHorizontal),
        ("x", Action::ClosePane),
        ("P", Action::TogglePalette),
        (",", Action::OpenSettings),
        ("<", Action::OpenSettings),
    ];
    for (key, expected) in cases {
        assert_eq!(
            resolve(&character(key), unidentified(), CTRL_SHIFT),
            Some(expected),
            "key {key}"
        );
    }
}

#[test]
fn requires_modifiers() {
    let key = character("q");
    assert_eq!(resolve(&key, unidentified(), ModifiersState::CONTROL), None);
    assert_eq!(resolve(&key, unidentified(), ModifiersState::SHIFT), None);
    assert_eq!(resolve(&key, unidentified(), ModifiersState::empty()), None);
    let with_alt = CTRL_SHIFT.union(ModifiersState::ALT);
    assert_eq!(resolve(&key, unidentified(), with_alt), None);
    let with_super = CTRL_SHIFT.union(ModifiersState::SUPER);
    assert_eq!(resolve(&key, unidentified(), with_super), None);
    assert_eq!(
        resolve(&character("a"), unidentified(), ModifiersState::CONTROL),
        None
    );
}
