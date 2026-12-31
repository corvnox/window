// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::resolve;
use super::support::{CTRL_SHIFT, character, unidentified};
use crate::input::Action;
use winit::keyboard::ModifiersState;

#[test]
fn ctrl_alt_bindings_switch_skins_and_toggle_modules() {
    let mods = ModifiersState::CONTROL.union(ModifiersState::ALT);
    let cases = [
        ("]", Action::NextSkin),
        ("[", Action::PreviousSkin),
        ("t", Action::ToggleTabBar),
        ("m", Action::ToggleMenuBar),
        ("s", Action::ToggleStatusBar),
        ("b", Action::ToggleSidebar),
        ("h", Action::ToggleTitlebar),
    ];
    for (key, expected) in cases {
        assert_eq!(
            resolve(&character(key), unidentified(), mods),
            Some(expected),
            "key {key}"
        );
    }
    assert_eq!(resolve(&character("z"), unidentified(), mods), None);
    assert_eq!(
        resolve(&character("t"), unidentified(), CTRL_SHIFT),
        Some(Action::NewTab)
    );
}
