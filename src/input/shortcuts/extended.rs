// SPDX-License-Identifier: GPL-3.0-or-later

//! Default shortcuts for Fase 1 actions (F-keys and unused chords).

use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::super::actions::Action;
use super::modifiers::{ctrl_alt, ctrl_shift, plain};

pub(super) fn resolve_extended(logical: &Key, mods: ModifiersState) -> Option<Action> {
    if plain(mods) {
        match logical {
            Key::Named(NamedKey::F2) => return Some(Action::RenameTab),
            Key::Named(NamedKey::F3) => return Some(Action::SearchNext),
            Key::Named(NamedKey::F4) => return Some(Action::TogglePinTab),
            Key::Named(NamedKey::F5) => return Some(Action::QuickTabSelector),
            Key::Named(NamedKey::F6) => return Some(Action::TogglePaneZoom),
            Key::Named(NamedKey::F7) => return Some(Action::ToggleCopyMode),
            Key::Named(NamedKey::F8) => return Some(Action::ToggleQuake),
            Key::Named(NamedKey::F9) => return Some(Action::ToggleNotificationCenter),
            _ => {}
        }
    }
    if ctrl_shift(mods) {
        match logical {
            Key::Named(NamedKey::PageUp) => return Some(Action::MoveTabLeft),
            Key::Named(NamedKey::PageDown) => return Some(Action::MoveTabRight),
            Key::Character(text) => match text.chars().next()?.to_ascii_lowercase() {
                'r' => return Some(Action::RenameTab),
                'z' => return Some(Action::TogglePaneZoom),
                'b' => return Some(Action::ToggleBroadcast),
                'l' => return Some(Action::QuickTabSelector),
                'o' => return Some(Action::OpenLink),
                _ => {}
            },
            _ => {}
        }
    }
    if ctrl_alt(mods)
        && let Key::Character(text) = logical
    {
        match text.chars().next()?.to_ascii_lowercase() {
            'q' => return Some(Action::ToggleQuake),
            'n' => return Some(Action::ToggleNotificationCenter),
            'r' => return Some(Action::ExportScrollback),
            _ => {}
        }
    }
    None
}
