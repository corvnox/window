// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::resolve;
use super::support::{CTRL_SHIFT, character, physical};
use crate::input::Action;
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey};

#[test]
fn extended_function_and_modifier_shortcuts() {
    let empty = ModifiersState::empty();
    for (named, expected) in [
        (NamedKey::F2, Action::RenameTab),
        (NamedKey::F3, Action::SearchNext),
        (NamedKey::F4, Action::TogglePinTab),
        (NamedKey::F5, Action::QuickTabSelector),
        (NamedKey::F6, Action::TogglePaneZoom),
        (NamedKey::F7, Action::ToggleCopyMode),
        (NamedKey::F8, Action::ToggleQuake),
        (NamedKey::F9, Action::ToggleNotificationCenter),
    ] {
        assert_eq!(
            resolve(&Key::Named(named), physical(KeyCode::F1), empty),
            Some(expected),
            "{named:?}"
        );
    }
    assert_eq!(
        resolve(
            &Key::Character("r".into()),
            physical(KeyCode::KeyR),
            CTRL_SHIFT
        ),
        Some(Action::RenameTab)
    );
    assert_eq!(
        resolve(
            &Key::Character("z".into()),
            physical(KeyCode::KeyZ),
            CTRL_SHIFT
        ),
        Some(Action::TogglePaneZoom)
    );
    assert_eq!(
        resolve(
            &Key::Named(NamedKey::PageUp),
            physical(KeyCode::PageUp),
            CTRL_SHIFT
        ),
        Some(Action::MoveTabLeft)
    );
    let ctrl_alt = ModifiersState::CONTROL.union(ModifiersState::ALT);
    assert_eq!(
        resolve(
            &Key::Character("q".into()),
            physical(KeyCode::KeyQ),
            ctrl_alt
        ),
        Some(Action::ToggleQuake)
    );
    assert_eq!(
        resolve(
            &character("q"),
            physical(KeyCode::KeyQ),
            ModifiersState::CONTROL
        ),
        None
    );
}
