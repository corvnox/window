// SPDX-License-Identifier: GPL-3.0-or-later

use crate::clipboard::PasteRisk;
use crate::config::WindowConfig;
use crate::input::UiKey;
use crate::ui::{OverlayOutcome, OverlayState};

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
