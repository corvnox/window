// SPDX-License-Identifier: GPL-3.0-or-later

//! Named-key shortcuts for fullscreen and tab navigation.

use winit::keyboard::{ModifiersState, NamedKey};

use super::super::actions::Action;
use super::modifiers::{ctrl_only, plain};

pub(super) fn resolve_named(named: NamedKey, mods: ModifiersState) -> Option<Action> {
    match named {
        NamedKey::F11 if plain(mods) => Some(Action::ToggleFullscreen),
        NamedKey::Tab if ctrl_only(mods) => {
            if mods.shift_key() {
                Some(Action::PreviousTab)
            } else {
                Some(Action::NextTab)
            }
        }
        _ => None,
    }
}
