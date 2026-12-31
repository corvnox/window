// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::resolve;
use super::support::{CTRL_SHIFT, physical};
use crate::input::Action;
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey};

#[test]
fn tab_navigation_and_f11() {
    let tab = Key::Named(NamedKey::Tab);
    assert_eq!(
        resolve(&tab, physical(KeyCode::Tab), ModifiersState::CONTROL),
        Some(Action::NextTab)
    );
    assert_eq!(
        resolve(&tab, physical(KeyCode::Tab), CTRL_SHIFT),
        Some(Action::PreviousTab)
    );
    assert_eq!(
        resolve(&tab, physical(KeyCode::Tab), ModifiersState::empty()),
        None
    );
    let ctrl_alt = ModifiersState::CONTROL.union(ModifiersState::ALT);
    assert_eq!(resolve(&tab, physical(KeyCode::Tab), ctrl_alt), None);

    let f11 = Key::Named(NamedKey::F11);
    assert_eq!(
        resolve(&f11, physical(KeyCode::F11), ModifiersState::empty()),
        Some(Action::ToggleFullscreen)
    );
    assert_eq!(
        resolve(&f11, physical(KeyCode::F11), ModifiersState::CONTROL),
        None
    );
    assert_eq!(
        resolve(&f11, physical(KeyCode::F11), ModifiersState::SHIFT),
        None
    );
}
