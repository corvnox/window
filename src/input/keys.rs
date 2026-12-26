// SPDX-License-Identifier: GPL-3.0-or-later

//! Winit logical keys mapped to modal-overlay navigation keys.

use winit::keyboard::{Key, NamedKey};

/// Logical key consumed by the command palette and settings modal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiKey {
    /// Move selection up (palette) or previous field (settings).
    Up,
    /// Move selection down (palette) or next field (settings).
    Down,
    /// Decrement / previous option in settings.
    Left,
    /// Increment / next option in settings.
    Right,
    /// Execute the selection or commit the settings draft.
    Enter,
    /// Close the overlay without applying.
    Escape,
    /// Delete the last palette query character.
    Backspace,
    /// Insert a space in the palette or toggle the settings row.
    Space,
    /// Printable character typed into the palette query.
    Char(char),
}

/// Maps a winit key event to an overlay key.
///
/// Returns `None` for keys overlays ignore (function keys, tab, modifiers,
/// control characters). Printable text is taken from the logical key first and
/// falls back to `text` for layouts that report an unidentified key.
#[must_use]
pub fn overlay_key(logical: &Key, text: Option<&str>) -> Option<UiKey> {
    match logical {
        Key::Named(NamedKey::ArrowUp) => Some(UiKey::Up),
        Key::Named(NamedKey::ArrowDown) => Some(UiKey::Down),
        Key::Named(NamedKey::ArrowLeft) => Some(UiKey::Left),
        Key::Named(NamedKey::ArrowRight) => Some(UiKey::Right),
        Key::Named(NamedKey::Enter) => Some(UiKey::Enter),
        Key::Named(NamedKey::Escape) => Some(UiKey::Escape),
        Key::Named(NamedKey::Backspace) => Some(UiKey::Backspace),
        Key::Named(NamedKey::Space) => Some(UiKey::Space),
        Key::Character(value) => value
            .chars()
            .next()
            .filter(|ch| !ch.is_control())
            .map(UiKey::Char),
        Key::Named(_) | Key::Dead(_) | Key::Unidentified(_) => text
            .and_then(|value| value.chars().next())
            .filter(|ch| !ch.is_control())
            .map(UiKey::Char),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_navigation_printable_and_ignored_keys() {
        let named = |key| overlay_key(&Key::Named(key), None);
        assert_eq!(named(NamedKey::ArrowUp), Some(UiKey::Up));
        assert_eq!(named(NamedKey::ArrowDown), Some(UiKey::Down));
        assert_eq!(named(NamedKey::ArrowLeft), Some(UiKey::Left));
        assert_eq!(named(NamedKey::ArrowRight), Some(UiKey::Right));
        assert_eq!(named(NamedKey::Enter), Some(UiKey::Enter));
        assert_eq!(named(NamedKey::Escape), Some(UiKey::Escape));
        assert_eq!(named(NamedKey::Backspace), Some(UiKey::Backspace));
        assert_eq!(named(NamedKey::Space), Some(UiKey::Space));
        assert_eq!(named(NamedKey::F11), None);
        assert_eq!(named(NamedKey::Tab), None);

        let character = Key::Character("ab".into());
        assert_eq!(overlay_key(&character, None), Some(UiKey::Char('a')));
        assert_eq!(overlay_key(&Key::Character("\u{7f}".into()), None), None);
        let unidentified = Key::Unidentified(winit::keyboard::NativeKey::Unidentified);
        assert_eq!(
            overlay_key(&unidentified, Some("+")),
            Some(UiKey::Char('+'))
        );
        assert_eq!(overlay_key(&unidentified, Some("\u{1}")), None);
        assert_eq!(overlay_key(&unidentified, None), None);
    }
}
