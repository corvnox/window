// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal overlay controller combining the command palette and settings model.
//!
//! [`OverlayState`] is pure: it turns [`UiKey`] presses into an
//! [`OverlayOutcome`] that the event loop applies (dispatch an action or apply
//! a committed config). Rendering and window effects stay in the app layer.

use crate::config::WindowConfig;
use crate::input::{Action, UiKey};

use super::palette::PaletteState;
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
}

/// Command palette and settings modal state for one window.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OverlayState {
    /// Command palette model.
    pub palette: PaletteState,
    /// Settings modal model.
    pub settings: SettingsState,
}

impl OverlayState {
    /// Creates both overlays closed.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether any overlay is open and should receive keyboard input.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.palette.is_open() || self.settings.is_open()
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

    /// Opens or closes the palette, closing the settings modal first.
    pub fn toggle_palette(&mut self) {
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
        if self.settings.is_open() {
            self.settings.close();
        } else {
            self.palette.close();
            self.settings.open_with_skins(config, skins);
        }
    }

    /// Closes both overlays.
    pub fn close_all(&mut self) {
        self.palette.close();
        self.settings.close();
    }

    /// Routes a logical key to the open overlay.
    pub fn handle_key(&mut self, key: UiKey) -> OverlayOutcome {
        if self.palette.is_open() {
            return self.handle_palette_key(key);
        }
        if self.settings.is_open() {
            return self.handle_settings_key(key);
        }
        OverlayOutcome::Ignored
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
        assert_eq!(overlay.settings.value_label(), "17");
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
        assert_eq!(overlay.settings.value_label(), "dracula");

        match overlay.handle_key(UiKey::Enter) {
            OverlayOutcome::ApplyConfig(committed) => {
                assert_eq!(committed.font.size, 17);
                assert!((committed.opacity - 0.95).abs() < 1.0e-6);
                assert_eq!(committed.titlebar_mode, TitlebarMode::Custom);
                assert_eq!(committed.theme.preset, ThemePreset::Dracula);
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
