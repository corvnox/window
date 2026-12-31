// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard routing for the open overlay.

use crate::input::{Action, UiKey};

use super::outcome::OverlayOutcome;
use super::state::OverlayState;

impl OverlayState {
    /// Routes a logical key to the open overlay.
    pub fn handle_key(&mut self, key: UiKey) -> OverlayOutcome {
        if self.paste.is_open() {
            return self.handle_paste_key(key);
        }
        if self.palette.is_open() {
            return self.handle_palette_key(key);
        }
        if self.settings.is_open() {
            return self.handle_settings_key(key);
        }
        OverlayOutcome::Ignored
    }

    fn handle_paste_key(&mut self, key: UiKey) -> OverlayOutcome {
        match key {
            UiKey::Enter | UiKey::Char('y' | 'Y') => match self.paste.take() {
                Some(text) => OverlayOutcome::ConfirmPaste(text),
                None => OverlayOutcome::Handled,
            },
            UiKey::Escape | UiKey::Char('n' | 'N') => {
                self.paste.cancel();
                OverlayOutcome::Handled
            }
            _ => OverlayOutcome::Handled,
        }
    }

    fn handle_palette_key(&mut self, key: UiKey) -> OverlayOutcome {
        match key {
            UiKey::Escape => self.palette.close(),
            UiKey::Enter => {
                if let Some(action) = self.palette.selected_action() {
                    self.palette.close();
                    match action {
                        // The palette is already closed; toggling again would
                        // immediately reopen it.
                        Action::TogglePalette => return OverlayOutcome::Handled,
                        other => return OverlayOutcome::ApplyAction(other),
                    }
                }
            }
            UiKey::Up => self.palette.move_previous(),
            UiKey::Down => self.palette.move_next(),
            UiKey::Backspace => self.palette.backspace(),
            UiKey::Space => self.palette.insert_char(' '),
            UiKey::Char(ch) => self.palette.insert_char(ch),
            UiKey::Left | UiKey::Right => {}
        }
        OverlayOutcome::Handled
    }

    fn handle_settings_key(&mut self, key: UiKey) -> OverlayOutcome {
        match key {
            UiKey::Escape => self.settings.close(),
            UiKey::Enter => {
                let config = self.settings.commit();
                return OverlayOutcome::ApplyConfig(config);
            }
            UiKey::Up => self.settings.previous_field(),
            UiKey::Down => self.settings.next_field(),
            UiKey::Left | UiKey::Backspace => self.settings.decrement(),
            UiKey::Right => self.settings.increment(),
            UiKey::Space => {
                self.settings.toggle();
            }
            UiKey::Char('+' | '=') => self.settings.increment(),
            UiKey::Char('-' | '_') => self.settings.decrement(),
            UiKey::Char(_) => {}
        }
        OverlayOutcome::Handled
    }
}
