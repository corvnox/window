// SPDX-License-Identifier: GPL-3.0-or-later

//! Modifier+key chord matching.

use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::key::ChordKey;
use super::parse::function_number;

/// Parsed modifier+key chord.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Chord {
    /// Control modifier.
    pub ctrl: bool,
    /// Alt modifier.
    pub alt: bool,
    /// Shift modifier.
    pub shift: bool,
    /// Super/logo modifier.
    pub super_key: bool,
    /// Key token.
    pub key: ChordKey,
}

impl Chord {
    /// Matches a winit logical key and modifier state.
    #[must_use]
    pub fn matches(&self, key: &Key, mods: ModifiersState) -> bool {
        if self.ctrl != mods.control_key()
            || self.alt != mods.alt_key()
            || self.shift != mods.shift_key()
            || self.super_key != mods.super_key()
        {
            return false;
        }
        match (&self.key, key) {
            (ChordKey::Char(expected), Key::Character(text)) => text
                .chars()
                .next()
                .is_some_and(|ch| ch.eq_ignore_ascii_case(expected)),
            (ChordKey::Function(number), Key::Named(named)) => {
                function_number(*named) == Some(*number)
            }
            (ChordKey::Enter, Key::Named(NamedKey::Enter)) => true,
            (ChordKey::Tab, Key::Named(NamedKey::Tab)) => true,
            (ChordKey::Backspace, Key::Named(NamedKey::Backspace)) => true,
            (ChordKey::Delete, Key::Named(NamedKey::Delete)) => true,
            (ChordKey::Escape, Key::Named(NamedKey::Escape)) => true,
            (ChordKey::Space, Key::Named(NamedKey::Space)) => true,
            (ChordKey::Up, Key::Named(NamedKey::ArrowUp)) => true,
            (ChordKey::Down, Key::Named(NamedKey::ArrowDown)) => true,
            (ChordKey::Left, Key::Named(NamedKey::ArrowLeft)) => true,
            (ChordKey::Right, Key::Named(NamedKey::ArrowRight)) => true,
            (ChordKey::PageUp, Key::Named(NamedKey::PageUp)) => true,
            (ChordKey::PageDown, Key::Named(NamedKey::PageDown)) => true,
            (ChordKey::Home, Key::Named(NamedKey::Home)) => true,
            (ChordKey::End, Key::Named(NamedKey::End)) => true,
            _ => false,
        }
    }
}
