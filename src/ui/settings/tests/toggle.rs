// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{FontConfig, ScrollbarMode, ThemePreset, TitlebarMode, WindowConfig};

use super::super::SettingsField;
use super::fixtures::{opened, select};

#[test]
fn toggle_edits_boolean_and_enum_fields() {
    let mut state = opened(&WindowConfig::default());
    assert!(!state.toggle());
    assert_eq!(state.value_label(), "8");
    select(&mut state, SettingsField::UseSystemFont);
    assert_eq!(state.value_label(), "true");
    assert!(state.toggle());
    assert!(!state.draft().system_font_enabled());
    assert_eq!(state.value_label(), "false");
    assert!(state.toggle());
    assert!(state.draft().system_font_enabled());
    assert!(state.toggle());
    assert!(!state.draft().system_font_enabled());
    state.adjust(1);
    state.increment();
    state.adjust(-1);
    state.decrement();
    assert!(!state.draft().system_font_enabled());
    assert_eq!(state.value_label(), "false");

    select(&mut state, SettingsField::TitlebarMode);
    assert_eq!(state.value_label(), "native");
    assert!(state.toggle());
    assert_eq!(state.draft().titlebar_mode, TitlebarMode::Custom);
    assert_eq!(state.value_label(), "custom");
    state.increment();
    assert_eq!(state.draft().titlebar_mode, TitlebarMode::Hidden);
    state.decrement();
    state.decrement();
    assert_eq!(state.draft().titlebar_mode, TitlebarMode::Native);

    select(&mut state, SettingsField::ThemePreset);
    assert_eq!(state.value_label(), "berlin");
    assert!(state.toggle());
    assert_eq!(state.draft().theme.preset, ThemePreset::London);
    assert_eq!(state.draft().theme.background, "#ffffff");
    state.increment();
    assert_eq!(state.draft().theme.preset, ThemePreset::Dracula);
    state.decrement();
    state.decrement();
    assert_eq!(state.draft().theme.preset, ThemePreset::Berlin);
    assert_eq!(state.value_label(), "berlin");

    select(&mut state, SettingsField::ScrollbarMode);
    assert_eq!(state.value_label(), "line");
    assert!(state.toggle());
    assert_eq!(state.draft().ui.scrollbar.mode, ScrollbarMode::Bar);
    assert_eq!(state.value_label(), "bar");
    state.increment();
    assert_eq!(state.draft().ui.scrollbar.mode, ScrollbarMode::Hidden);
    state.decrement();
    state.decrement();
    assert_eq!(state.draft().ui.scrollbar.mode, ScrollbarMode::Line);
    assert_eq!(state.value_label(), "line");
    select(&mut state, SettingsField::ScrollbarLineWidth);
    state.adjust(2);
    assert_eq!(state.draft().ui.scrollbar.line_width, 4);
    select(&mut state, SettingsField::ScrollbarMinThumb);
    state.adjust(8);
    assert_eq!(state.draft().ui.scrollbar.min_thumb, 32);
    select(&mut state, SettingsField::TabFontSize);
    state.adjust(2);
    assert_eq!(state.draft().ui.tabs.font_size, 15);
    select(&mut state, SettingsField::TabPaddingX);
    state.adjust(4);
    assert_eq!(state.draft().ui.tabs.padding_x, 18);
    select(&mut state, SettingsField::TabPaddingY);
    state.adjust(-2);
    assert_eq!(state.draft().ui.tabs.padding_y, 3);

    let disabled = WindowConfig {
        font: FontConfig {
            use_system: false,
            ..FontConfig::default()
        },
        ..WindowConfig::default()
    };
    let mut state = opened(&disabled);
    select(&mut state, SettingsField::UseSystemFont);
    assert_eq!(state.value_label(), "false");
    state.toggle();
    assert_eq!(state.value_label(), "true");
}
