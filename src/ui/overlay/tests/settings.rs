// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{ThemePreset, TitlebarMode, WindowConfig};
use crate::input::UiKey;
use crate::ui::{OverlayOutcome, OverlayState};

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
