// SPDX-License-Identifier: GPL-3.0-or-later

//! Explicit clipboard access and paste shortcut handling.

use winit::event::ElementState;
use winit::keyboard::{Key, ModifiersState, PhysicalKey};

const MAX_PASTE_BYTES: usize = 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum PasteAction {
    Paste,
    Ignore,
    Forward,
}

#[derive(Default)]
pub(crate) struct PasteShortcut {
    captured: Option<PhysicalKey>,
}

impl PasteShortcut {
    pub(crate) fn handle(
        &mut self,
        physical: PhysicalKey,
        logical: &Key,
        state: ElementState,
        repeat: bool,
        modifiers: ModifiersState,
    ) -> PasteAction {
        if self.captured == Some(physical) {
            if state == ElementState::Released {
                self.captured = None;
                return PasteAction::Ignore;
            }

            if repeat {
                return PasteAction::Ignore;
            }

            self.captured = None;
        }

        if state == ElementState::Pressed
            && !repeat
            && modifiers == (ModifiersState::CONTROL | ModifiersState::SHIFT)
            && matches!(logical, Key::Character(text) if text.eq_ignore_ascii_case("v"))
        {
            self.captured = Some(physical);
            return PasteAction::Paste;
        }

        PasteAction::Forward
    }
}

fn allowed_text(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_PASTE_BYTES && !text.chars().any(char::is_control)
}

pub(crate) fn read_text() -> Option<String> {
    match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.get_text()) {
        Ok(text) if allowed_text(&text) => Some(text),
        Ok(_) => {
            eprintln!("Corvnox: empty, multiline or oversized clipboard");
            None
        }
        Err(_) => {
            eprintln!("Corvnox: clipboard unavailable");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::KeyCode;

    #[test]
    fn paste_shortcut_consumes_repeat_and_release() {
        let mut shortcut = PasteShortcut::default();
        let physical = PhysicalKey::Code(KeyCode::KeyV);
        let logical = Key::Character("V".into());
        let modifiers = ModifiersState::CONTROL | ModifiersState::SHIFT;

        assert_eq!(
            shortcut.handle(physical, &logical, ElementState::Pressed, false, modifiers),
            PasteAction::Paste
        );

        assert_eq!(
            shortcut.handle(physical, &logical, ElementState::Pressed, true, modifiers),
            PasteAction::Ignore
        );

        assert_eq!(
            shortcut.handle(
                physical,
                &logical,
                ElementState::Released,
                false,
                ModifiersState::empty()
            ),
            PasteAction::Ignore
        );
    }

    #[test]
    fn ordinary_control_v_is_forwarded() {
        let mut shortcut = PasteShortcut::default();

        assert_eq!(
            shortcut.handle(
                PhysicalKey::Code(KeyCode::KeyV),
                &Key::Character("v".into()),
                ElementState::Pressed,
                false,
                ModifiersState::CONTROL,
            ),
            PasteAction::Forward
        );
    }

    #[test]
    fn paste_rejects_control_characters_and_large_text() {
        assert!(allowed_text("Corvnox Violet"));
        assert!(allowed_text("España"));
        assert!(!allowed_text(""));
        assert!(!allowed_text("one\ntwo"));
        assert!(!allowed_text("\x1b[201~"));
        assert!(!allowed_text(&"x".repeat(MAX_PASTE_BYTES + 1)));
    }
}
