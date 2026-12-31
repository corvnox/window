// SPDX-License-Identifier: GPL-3.0-or-later

use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::config::{ShortcutBindingConfig, ShortcutsConfig};
use crate::input::Action;

use super::*;

#[test]
fn parses_chords_and_rejects_bad_input() {
    let chord = parse_chord("Ctrl+Shift+Y").unwrap();
    assert!(chord.ctrl && chord.shift && !chord.alt);
    assert_eq!(chord.key, ChordKey::Char('Y'));
    assert!(chord.matches(&Key::Character("y".into()), mods(true, true, false)));
    assert!(!chord.matches(&Key::Character("Y".into()), mods(true, false, false)));
    let f2 = parse_chord("F2").unwrap();
    assert_eq!(f2.key, ChordKey::Function(2));
    assert!(f2.matches(&Key::Named(NamedKey::F2), ModifiersState::empty()));
    let page = parse_chord("Alt+PageUp").unwrap();
    assert_eq!(page.key, ChordKey::PageUp);
    assert!(parse_chord("").is_err());
    assert!(parse_chord("Ctrl+").is_err());
    assert!(parse_chord("Hyper+X").is_err());
    assert!(parse_chord("Ctrl+F99").is_err());
    assert!(parse_chord("Ctrl+ab").is_err());
}

#[test]
fn map_overrides_and_disabled_behavior() {
    let config = ShortcutsConfig {
        enabled: true,
        bindings: vec![
            ShortcutBindingConfig {
                action: "RenameTab".into(),
                keys: "F2".into(),
            },
            ShortcutBindingConfig {
                action: "ToggleQuake".into(),
                keys: "F2".into(),
            },
            ShortcutBindingConfig {
                action: "NotAnAction".into(),
                keys: "F3".into(),
            },
        ],
    };
    let map = ShortcutMap::from_config(&config);
    assert_eq!(map.len(), 1);
    assert_eq!(
        map.resolve(&Key::Named(NamedKey::F2), ModifiersState::empty()),
        Some(Action::ToggleQuake)
    );
    assert_eq!(
        map.resolve(&Key::Named(NamedKey::F3), ModifiersState::empty()),
        None
    );
    let disabled = ShortcutMap::from_config(&ShortcutsConfig {
        enabled: false,
        bindings: config.bindings,
    });
    assert!(disabled.is_empty());
    assert_eq!(
        disabled.resolve(&Key::Named(NamedKey::F2), ModifiersState::empty()),
        None
    );
}

fn mods(ctrl: bool, shift: bool, alt: bool) -> ModifiersState {
    let mut state = ModifiersState::empty();
    state.set(ModifiersState::CONTROL, ctrl);
    state.set(ModifiersState::SHIFT, shift);
    state.set(ModifiersState::ALT, alt);
    state
}
