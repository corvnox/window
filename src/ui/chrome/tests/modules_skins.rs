// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_skins::{ModuleId, SkinDefinition, SkinId, SkinRegistry};

use super::super::ChromeGeometry;
use crate::config::{TitlebarMode, UiConfig};

#[test]
fn attached_menu_status_and_sidebar_modules_shrink_content() {
    let mut config = UiConfig::default();
    config.set_module(ModuleId::MenuBar, true);
    config.set_module(ModuleId::StatusBar, true);
    config.set_module(ModuleId::Sidebar, true);
    let chrome = ChromeGeometry::from_config(&config, TitlebarMode::Custom, 1.0);
    assert_eq!(chrome.menu_bar_height, 24);
    assert_eq!(chrome.titlebar_height, 32);
    assert_eq!(chrome.tab_bar_height, 36);
    assert_eq!(chrome.status_bar_height, 22);
    assert_eq!(chrome.sidebar_width, 200);
    let content = chrome.content_rect(1000, 800);
    assert_eq!((content.x, content.y), (200, 92));
    assert_eq!((content.width, content.height), (800, 686));
    assert_eq!(chrome.menu_bar_rect(1000, 800).y, 0);
    assert_eq!(chrome.titlebar_rect(1000, 800).y, 24);
    assert_eq!(chrome.tab_bar_rect(1000, 800).y, 56);
    assert_eq!(chrome.status_bar_rect(1000, 800).y, 778);
    let sidebar = chrome.sidebar_rect(1000, 800);
    assert_eq!(
        (sidebar.x, sidebar.y, sidebar.width, sidebar.height),
        (0, 92, 200, 686)
    );
    // Detaching the tab bar hides it even when a height is configured.
    config.set_module(ModuleId::TabBar, false);
    let detached = ChromeGeometry::from_config(&config, TitlebarMode::Custom, 1.0);
    assert_eq!(detached.tab_bar_height, 0);
    assert_eq!(detached.content_rect(1000, 800).y, 56);
}

#[test]
fn skins_have_distinct_titlebar_heights() {
    for (name, expected) in [
        ("macos-terminal", 28),
        ("iterm2", 30),
        ("kitty", 32),
        ("powershell", 32),
    ] {
        let config = UiConfig {
            skin: String::from(name),
            ..UiConfig::default()
        };
        let chrome = ChromeGeometry::from_config(&config, TitlebarMode::Custom, 1.0);
        assert_eq!(chrome.titlebar_height, expected, "{name}");
        assert_eq!(chrome.skin.name, name);
    }
}

#[test]
fn custom_skin_geometry_and_unknown_fallback_use_registry() {
    let mut registry = SkinRegistry::builtin();
    let mut custom = SkinDefinition::from(SkinId::Kitty);
    custom.name = String::from("aurora");
    custom.label = String::from("Aurora");
    custom.titlebar.height = 44;
    custom.menu_enabled = true;
    registry.register(custom).expect("register custom");
    let config = UiConfig {
        skin: String::from("aurora"),
        ..UiConfig::default()
    };
    let chrome =
        ChromeGeometry::from_config_with_registry(&config, TitlebarMode::Custom, 1.0, &registry);
    assert_eq!(chrome.titlebar_height, 44);
    assert_eq!(chrome.menu_bar_height, 24);
    assert_eq!(chrome.skin.label, "Aurora");

    let unknown = UiConfig {
        skin: String::from("ghost"),
        ..UiConfig::default()
    };
    let fallback =
        ChromeGeometry::from_config_with_registry(&unknown, TitlebarMode::Custom, 1.0, &registry);
    assert_eq!(fallback.skin.name, "kitty");
    assert_eq!(fallback.titlebar_height, 32);
}
