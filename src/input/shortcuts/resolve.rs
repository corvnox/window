// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level shortcut resolution dispatch.

use winit::keyboard::{Key, ModifiersState, PhysicalKey};

use super::super::actions::Action;
use super::character::resolve_character;
use super::extended::resolve_extended;
use super::named::resolve_named;

/// Resolves a winit key event into a host action, if one matches.
///
/// Ctrl+Shift bindings require exactly Ctrl and Shift (Alt and Super are
/// rejected), Ctrl+Tab accepts Ctrl with optional Shift, and F11 requires a
/// plain key press without modifiers. Shifted US-layout characters such as
/// `+`, `_`, `)`, `{` and `}` are accepted alongside their unshifted keys;
/// other non-letter keys fall back to their physical position for zoom and
/// pane bindings.
#[must_use]
pub fn resolve(logical: &Key, physical: PhysicalKey, mods: ModifiersState) -> Option<Action> {
    if let Some(action) = resolve_extended(logical, mods) {
        return Some(action);
    }
    match logical {
        Key::Named(named) => resolve_named(*named, mods),
        Key::Character(text) => resolve_character(text, physical, mods),
        Key::Dead(_) | Key::Unidentified(_) => None,
    }
}
