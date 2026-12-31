// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{ModuleId, SkinId, UiConfig, WindowConfig};

use super::super::{SettingsField, SettingsState};
use super::fixtures::{opened, select};

#[test]
fn skin_and_module_fields_cycle_toggle_and_commit() {
    let config = WindowConfig::default();
    let mut state = opened(&config);
    select(&mut state, SettingsField::InterfaceSkin);
    assert_eq!(state.value_label(), "kitty");
    state.increment();
    assert_eq!(state.value_label(), "powershell");
    state.decrement();
    state.decrement();
    assert_eq!(state.value_label(), "iterm2");
    select(&mut state, SettingsField::MenuBarModule);
    assert_eq!(state.value_label(), "true");
    assert!(state.toggle());
    assert_eq!(state.value_label(), "false");
    select(&mut state, SettingsField::SidebarModule);
    assert_eq!(state.value_label(), "false");
    assert!(state.toggle());
    assert_eq!(state.value_label(), "true");
    let committed = state.commit();
    assert_eq!(committed.ui.skin, "iterm2");
    assert!(!committed.ui.module_enabled(ModuleId::MenuBar));
    assert!(committed.ui.module_enabled(ModuleId::Sidebar));
}

#[test]
fn interface_skin_cycles_through_custom_registry_order() {
    let config = WindowConfig::default();
    let mut skins: Vec<String> = SkinId::ALL
        .iter()
        .map(|skin| skin.as_str().to_owned())
        .collect();
    skins.push(String::from("aurora"));
    let mut state = SettingsState::default();
    state.open_with_skins(&config, &skins);
    select(&mut state, SettingsField::InterfaceSkin);
    assert_eq!(state.value_label(), "kitty");
    state.increment();
    assert_eq!(state.value_label(), "powershell");
    state.increment();
    assert_eq!(state.value_label(), "aurora");
    state.increment();
    assert_eq!(state.value_label(), "macos-terminal");
    state.decrement();
    assert_eq!(state.value_label(), "aurora");
    assert!(state.toggle());
    assert_eq!(state.value_label(), "macos-terminal");
    // An unknown configured name resolves through kitty before cycling.
    let unknown = WindowConfig {
        ui: UiConfig {
            skin: String::from("ghost"),
            ..UiConfig::default()
        },
        ..WindowConfig::default()
    };
    let mut state = SettingsState::default();
    state.open_with_skins(&unknown, &skins);
    select(&mut state, SettingsField::InterfaceSkin);
    state.increment();
    assert_eq!(state.value_label(), "powershell");
}
