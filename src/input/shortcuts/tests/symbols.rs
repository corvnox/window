// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::resolve;
use super::support::{CTRL_SHIFT, character, physical, unidentified};
use crate::input::Action;
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};

#[test]
fn zoom_and_pane_keys_accept_shifted_symbols_and_physical_fallback() {
    let cases = [
        ("=", None, Action::ZoomIn),
        ("+", Some(KeyCode::Equal), Action::ZoomIn),
        ("-", None, Action::ZoomOut),
        ("_", Some(KeyCode::Minus), Action::ZoomOut),
        ("0", None, Action::ZoomReset),
        (")", Some(KeyCode::Digit0), Action::ZoomReset),
        ("}", Some(KeyCode::BracketRight), Action::FocusNextPane),
        ("{", Some(KeyCode::BracketLeft), Action::FocusPreviousPane),
    ];
    for (key, code, expected) in cases {
        let physical = code.map_or_else(unidentified, PhysicalKey::Code);
        assert_eq!(
            resolve(&character(key), physical, CTRL_SHIFT),
            Some(expected),
            "key {key}"
        );
    }
    assert_eq!(
        resolve(&character("?"), physical(KeyCode::Equal), CTRL_SHIFT),
        Some(Action::ZoomIn)
    );
    assert_eq!(
        resolve(&character("g"), physical(KeyCode::NumpadAdd), CTRL_SHIFT),
        None
    );
    assert_eq!(
        resolve(
            &character("+"),
            physical(KeyCode::Equal),
            ModifiersState::CONTROL
        ),
        None
    );
    assert_eq!(
        resolve(&character("?"), physical(KeyCode::KeyP), CTRL_SHIFT),
        Some(Action::TogglePalette)
    );
    assert_eq!(
        resolve(&character("?"), physical(KeyCode::Comma), CTRL_SHIFT),
        Some(Action::OpenSettings)
    );
}
