// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal overlay controller combining the command palette and settings model.
//!
//! [`OverlayState`] is pure: it turns [`UiKey`] presses into an
//! [`OverlayOutcome`] that the event loop applies (dispatch an action or apply
//! a committed config). Rendering and window effects stay in the app layer.

use crate::clipboard::PasteRisk;
use crate::config::WindowConfig;
use crate::input::{Action, UiKey};

use super::palette::PaletteState;
use super::paste_confirm::PasteConfirmState;
use super::settings::SettingsState;

/// What the event loop should do after an overlay key press.
///
/// `ApplyConfig` carries the complete committed config by value; the size
/// difference between variants is intentional.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq)]
pub enum OverlayOutcome {
    /// No overlay is open; the key belongs to shortcuts/terminal input.
    Ignored,
    /// The overlay consumed the key and only needs a redraw.
    Handled,
    /// Close the palette/open state as done by the overlay and apply `action`.
    ApplyAction(Action),
    /// Commit the settings draft and apply it live.
    ApplyConfig(WindowConfig),
    /// Confirmed unsafe paste: send this clipboard text to the active PTY.
    ConfirmPaste(String),
}

/// Command palette, settings and paste-confirmation modal state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OverlayState {
    /// Command palette model.
    pub palette: PaletteState,
    /// Settings modal model.
    pub settings: SettingsState,
    /// Unsafe-paste confirmation modal model.
    pub paste: PasteConfirmState,
}

impl OverlayState {
    /// Creates all overlays closed.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether any overlay is open and should receive keyboard input.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.palette.is_open() || self.settings.is_open() || self.paste.is_open()
    }

    /// Whether the command palette is visible.
    #[must_use]
    pub fn palette_open(&self) -> bool {
        self.palette.is_open()
    }

    /// Whether the settings modal is visible.
    #[must_use]
    pub fn settings_open(&self) -> bool {
        self.settings.is_open()
    }

    /// Whether the unsafe-paste confirmation modal is visible.
    #[must_use]
    pub fn paste_open(&self) -> bool {
        self.paste.is_open()
    }

    /// Opens the unsafe-paste confirmation modal, closing other overlays.
    pub fn open_paste_confirm(&mut self, text: String, risk: PasteRisk) {
        self.palette.close();
        self.settings.close();
        self.paste.open(text, risk);
    }

    /// Opens or closes the palette, closing the settings modal first.
    pub fn toggle_palette(&mut self) {
        self.paste.cancel();
        if self.settings.is_open() {
            self.settings.close();
        }
        self.palette.toggle();
    }

    /// Opens or closes the settings modal, closing the palette first.
    ///
    /// Skin cycling uses the built-in list; the app layer uses
    /// [`Self::toggle_settings_with_skins`] to include registered custom skins.
    pub fn toggle_settings(&mut self, config: &WindowConfig) {
        self.toggle_settings_with_skins(config, &[]);
    }

    /// Opens or closes the settings modal with an explicit skin cycling list
    /// (built-ins first, then custom skins); closing ignores the list.
    pub fn toggle_settings_with_skins(&mut self, config: &WindowConfig, skins: &[String]) {
        self.paste.cancel();
        if self.settings.is_open() {
            self.settings.close();
        } else {
            self.palette.close();
            self.settings.open_with_skins(config, skins);
        }
    }

    /// Closes every overlay.
    pub fn close_all(&mut self) {
        self.palette.close();
        self.settings.close();
        self.paste.cancel();
    }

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ThemePreset, TitlebarMode};

    fn typed(overlay: &mut OverlayState, text: &str) -> OverlayOutcome {
        let mut outcome = OverlayOutcome::Handled;
        for ch in text.chars() {
            outcome = overlay.handle_key(UiKey::Char(ch));
        }
        outcome
    }

    #[test]
    fn closed_overlay_ignores_keys_and_toggles_are_exclusive() {
        let mut overlay = OverlayState::new();
        assert!(!overlay.is_open());
        assert_eq!(overlay.handle_key(UiKey::Enter), OverlayOutcome::Ignored);
        let config = WindowConfig::default();
        overlay.toggle_palette();
        assert!(overlay.palette_open());
        overlay.toggle_settings(&config);
        assert!(overlay.settings_open());
        assert!(!overlay.palette_open());
        overlay.toggle_palette();
        assert!(overlay.palette_open());
        assert!(!overlay.settings_open());
        overlay.close_all();
        assert!(!overlay.is_open());
    }

    #[test]
    fn palette_typing_navigation_and_execution_routes_actions() {
        let mut overlay = OverlayState::new();
        overlay.toggle_palette();
        typed(&mut overlay, "zoom out");
        assert_eq!(
            overlay.handle_key(UiKey::Enter),
            OverlayOutcome::ApplyAction(Action::ZoomOut)
        );
        assert!(!overlay.palette_open());

        overlay.toggle_palette();
        typed(&mut overlay, "tabx");
        overlay.handle_key(UiKey::Backspace);
        assert_eq!(overlay.palette.query, "tab");
        overlay.handle_key(UiKey::Down);
        assert_eq!(
            overlay.handle_key(UiKey::Enter),
            OverlayOutcome::ApplyAction(Action::CloseTab)
        );
        overlay.toggle_palette();
        typed(&mut overlay, "tab");
        assert_eq!(
            overlay.handle_key(UiKey::Enter),
            OverlayOutcome::ApplyAction(Action::NewTab)
        );

        overlay.toggle_palette();
        typed(&mut overlay, "command");
        assert_eq!(overlay.handle_key(UiKey::Enter), OverlayOutcome::Handled);
        assert!(!overlay.palette_open());

        overlay.toggle_palette();
        typed(&mut overlay, "no-such");
        assert_eq!(overlay.handle_key(UiKey::Enter), OverlayOutcome::Handled);
        assert!(overlay.palette_open());
        overlay.handle_key(UiKey::Escape);
        assert!(!overlay.palette_open());
    }

    #[test]
    fn paste_confirmation_enter_or_y_confirms_and_esc_or_n_cancels() {
        let risk = PasteRisk::assess("a\nb");
        let mut overlay = OverlayState::new();
        overlay.open_paste_confirm("a\nb".to_owned(), risk);
        assert!(overlay.paste_open());
        assert!(overlay.is_open());
        assert_eq!(
            overlay.handle_key(UiKey::Char('x')),
            OverlayOutcome::Handled
        );
        assert!(overlay.paste_open());
        assert_eq!(
            overlay.handle_key(UiKey::Enter),
            OverlayOutcome::ConfirmPaste("a\nb".to_owned())
        );
        assert!(!overlay.paste_open());

        overlay.open_paste_confirm("a\rb".to_owned(), PasteRisk::assess("a\rb"));
        assert_eq!(
            overlay.handle_key(UiKey::Char('y')),
            OverlayOutcome::ConfirmPaste("a\rb".to_owned())
        );
        overlay.open_paste_confirm("\u{1b}".to_owned(), PasteRisk::assess("\u{1b}"));
        assert_eq!(overlay.handle_key(UiKey::Escape), OverlayOutcome::Handled);
        assert!(!overlay.paste_open());
        overlay.open_paste_confirm("x\ny".to_owned(), PasteRisk::assess("x\ny"));
        assert_eq!(
            overlay.handle_key(UiKey::Char('n')),
            OverlayOutcome::Handled
        );
        assert!(!overlay.paste_open());
        overlay.open_paste_confirm("x\ny".to_owned(), PasteRisk::assess("x\ny"));
        assert_eq!(
            overlay.handle_key(UiKey::Char('Y')),
            OverlayOutcome::ConfirmPaste("x\ny".to_owned())
        );
    }

    #[test]
    fn paste_confirmation_is_exclusive_with_palette_and_settings() {
        let config = WindowConfig::default();
        let risk = PasteRisk::assess("a\nb");
        let mut overlay = OverlayState::new();
        overlay.toggle_palette();
        overlay.open_paste_confirm("a\nb".to_owned(), risk);
        assert!(overlay.paste_open());
        assert!(!overlay.palette_open());
        overlay.toggle_settings(&config);
        assert!(overlay.settings_open());
        assert!(!overlay.paste_open());
        overlay.open_paste_confirm("a\nb".to_owned(), risk);
        assert!(overlay.paste_open());
        assert!(!overlay.settings_open());
        overlay.close_all();
        assert!(!overlay.is_open());
    }

    #[test]
    fn settings_keys_adjust_cycle_commit_and_cancel() {
        let config = WindowConfig::default();
        let mut overlay = OverlayState::new();
        overlay.toggle_settings(&config);
        // Navigate to Font size and increment.
        for _ in 0..3 {
            overlay.handle_key(UiKey::Down);
        }
        assert_eq!(overlay.settings.current_field().label(), "Font size");
        overlay.handle_key(UiKey::Right);
        overlay.handle_key(UiKey::Char('+'));
        overlay.handle_key(UiKey::Left);
        assert_eq!(overlay.settings.value_label(), "13");
        // Opacity row: 100% -> 95%.
        overlay.handle_key(UiKey::Down);
        overlay.handle_key(UiKey::Down);
        assert_eq!(overlay.settings.value_label(), "100%");
        overlay.handle_key(UiKey::Char('-'));
        assert_eq!(overlay.settings.value_label(), "95%");
        // Titlebar mode toggled with space, then cycled right.
        overlay.handle_key(UiKey::Down);
        overlay.handle_key(UiKey::Space);
        assert_eq!(overlay.settings.value_label(), "custom");
        // Theme preset cycled with right.
        overlay.handle_key(UiKey::Down);
        overlay.handle_key(UiKey::Right);
        assert_eq!(overlay.settings.value_label(), "london");

        match overlay.handle_key(UiKey::Enter) {
            OverlayOutcome::ApplyConfig(committed) => {
                assert_eq!(committed.font.size, 13);
                assert!((committed.opacity - 0.95).abs() < 1.0e-6);
                assert_eq!(committed.titlebar_mode, TitlebarMode::Custom);
                assert_eq!(committed.theme.preset, ThemePreset::London);
            }
            other => panic!("expected ApplyConfig, got {other:?}"),
        }
        assert!(!overlay.settings_open());

        overlay.toggle_settings(&config);
        overlay.handle_key(UiKey::Down);
        overlay.handle_key(UiKey::Right);
        overlay.handle_key(UiKey::Escape);
        assert!(!overlay.settings_open());
        overlay.toggle_settings(&config);
        assert_eq!(overlay.settings.value_label(), "8");
    }
}
