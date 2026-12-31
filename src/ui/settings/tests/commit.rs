// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{FontConfig, ThemeConfig, ThemePreset, TitlebarMode, UiConfig, WindowConfig};

use super::super::SettingsField;
use super::fixtures::{opened, select};

#[test]
fn commit_returns_edited_draft_and_keeps_non_editable_fields() {
    let config = WindowConfig {
        title: "Custom Title".to_owned(),
        ui: UiConfig {
            tab_width: 240,
            ..UiConfig::default()
        },
        theme: ThemeConfig {
            background: "#010203".to_owned(),
            ..ThemeConfig::default()
        },
        font: FontConfig {
            use_system: false,
            ..FontConfig::default()
        },
        use_system_font: None,
        ..WindowConfig::default()
    };
    let mut state = opened(&config);
    state.adjust(4);
    assert_eq!(state.draft().cell_width, 12);
    state.next_field();
    state.adjust(-4);
    assert_eq!(state.draft().cell_height, 12);
    select(&mut state, SettingsField::UseSystemFont);
    assert!(state.toggle());
    select(&mut state, SettingsField::FontSize);
    state.adjust(2);
    assert_eq!(state.draft().font.size, 14);
    select(&mut state, SettingsField::OpacityPercent);
    state.adjust(-4);
    assert_eq!(state.value_label(), "80%");
    select(&mut state, SettingsField::TitlebarMode);
    state.toggle();
    select(&mut state, SettingsField::ThemePreset);
    state.toggle();
    let committed = state.commit();
    assert!(!state.is_open());
    assert_eq!(state.draft(), &committed);
    assert_eq!(committed.cell_width, 12);
    assert_eq!(committed.cell_height, 12);
    assert!(committed.system_font_enabled());
    assert_eq!(committed.font.size, 14);
    assert!((committed.opacity - 0.8).abs() < 1.0e-6);
    assert_eq!(committed.titlebar_mode, TitlebarMode::Custom);
    assert_eq!(committed.theme.preset, ThemePreset::London);
    assert_eq!(committed.theme.background, "#ffffff");
    assert_eq!(committed.ui.tab_width, 240);
    assert_eq!(committed.title, "Custom Title");

    let mut reopened = opened(&committed);
    assert_eq!(reopened.value_label(), "12");
    reopened.adjust(1);
    reopened.close();
    assert!(!reopened.is_open());
    assert_eq!(reopened.draft(), &committed);
    reopened.open(&committed);
    assert_eq!(reopened.value_label(), "12");
}
