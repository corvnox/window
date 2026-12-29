// SPDX-License-Identifier: GPL-3.0-or-later

//! Conventional Linux desktop shortcuts mapped to host actions.

use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};

use super::actions::Action;

fn ctrl_shift(mods: ModifiersState) -> bool {
    mods.control_key() && mods.shift_key() && !mods.alt_key() && !mods.super_key()
}

fn ctrl_only(mods: ModifiersState) -> bool {
    mods.control_key() && !mods.alt_key() && !mods.super_key()
}

fn plain(mods: ModifiersState) -> bool {
    !mods.control_key() && !mods.shift_key() && !mods.alt_key() && !mods.super_key()
}

fn ctrl_alt(mods: ModifiersState) -> bool {
    mods.control_key() && mods.alt_key() && !mods.shift_key() && !mods.super_key()
}

fn resolve_named(named: NamedKey, mods: ModifiersState) -> Option<Action> {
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

fn resolve_physical(physical: PhysicalKey, mods: ModifiersState) -> Option<Action> {
    if !ctrl_shift(mods) {
        return None;
    }
    let PhysicalKey::Code(code) = physical else {
        return None;
    };
    match code {
        KeyCode::Equal | KeyCode::NumpadAdd => Some(Action::ZoomIn),
        KeyCode::Minus | KeyCode::NumpadSubtract => Some(Action::ZoomOut),
        KeyCode::Digit0 | KeyCode::Numpad0 => Some(Action::ZoomReset),
        KeyCode::BracketLeft => Some(Action::FocusPreviousPane),
        KeyCode::BracketRight => Some(Action::FocusNextPane),
        KeyCode::KeyP => Some(Action::TogglePalette),
        KeyCode::Comma => Some(Action::OpenSettings),
        _ => None,
    }
}

fn resolve_character(text: &str, physical: PhysicalKey, mods: ModifiersState) -> Option<Action> {
    if ctrl_alt(mods) {
        let ch = text.chars().next()?.to_ascii_lowercase();
        return match ch {
            ']' | '}' => Some(Action::NextSkin),
            '[' | '{' => Some(Action::PreviousSkin),
            'h' => Some(Action::ToggleTitlebar),
            't' => Some(Action::ToggleTabBar),
            'm' => Some(Action::ToggleMenuBar),
            's' => Some(Action::ToggleStatusBar),
            'b' => Some(Action::ToggleSidebar),
            _ => None,
        };
    }
    if !ctrl_shift(mods) {
        return None;
    }
    let ch = text.chars().next()?.to_ascii_lowercase();
    match ch {
        'q' => Some(Action::Quit),
        't' => Some(Action::NewTab),
        'w' => Some(Action::CloseTab),
        'c' => Some(Action::CopyScreen),
        'f' => Some(Action::FindHistory),
        'v' => Some(Action::PasteClipboard),
        '=' | '+' => Some(Action::ZoomIn),
        '-' | '_' => Some(Action::ZoomOut),
        '0' | ')' => Some(Action::ZoomReset),
        'd' => Some(Action::SplitVertical),
        'e' => Some(Action::SplitHorizontal),
        'x' => Some(Action::ClosePane),
        ']' | '}' => Some(Action::FocusNextPane),
        '[' | '{' => Some(Action::FocusPreviousPane),
        'p' => Some(Action::TogglePalette),
        ',' | '<' => Some(Action::OpenSettings),
        _ if ch.is_ascii_alphabetic() => None,
        _ => resolve_physical(physical, mods),
    }
}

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
    match logical {
        Key::Named(named) => resolve_named(*named, mods),
        Key::Character(text) => resolve_character(text, physical, mods),
        Key::Dead(_) | Key::Unidentified(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::NativeKeyCode;

    const CTRL_SHIFT: ModifiersState = ModifiersState::CONTROL.union(ModifiersState::SHIFT);

    fn character(text: &str) -> Key {
        Key::Character(text.into())
    }

    fn unidentified() -> PhysicalKey {
        PhysicalKey::Unidentified(NativeKeyCode::Unidentified)
    }

    fn physical(code: KeyCode) -> PhysicalKey {
        PhysicalKey::Code(code)
    }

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
            resolve(
                &character("t"),
                unidentified(),
                ModifiersState::CONTROL.union(ModifiersState::SHIFT)
            ),
            Some(Action::NewTab)
        );
    }
}
