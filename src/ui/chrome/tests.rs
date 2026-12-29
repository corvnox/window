// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_skins::{ModuleId, SkinDefinition, SkinId, SkinRegistry};

use super::ChromeGeometry;
use crate::config::{TitlebarMode, UiConfig};
use crate::panes::Rect;

#[test]
fn content_and_pane_insets_scale() {
    let chrome = ChromeGeometry::from_config(&UiConfig::default(), TitlebarMode::Native, 2.0);
    assert_eq!(chrome.titlebar_height, 0);
    assert_eq!(chrome.tab_bar_height, 72);
    assert_eq!(chrome.menu_bar_height, 0);
    assert_eq!(chrome.status_bar_height, 0);
    assert_eq!(chrome.sidebar_width, 0);
    assert_eq!(chrome.pane_gap, 4);
    assert_eq!(chrome.pane_border, 0);
    let content = chrome.content_rect(1000, 800);
    assert_eq!((content.y, content.height), (72, 728));
    let tab_bar = chrome.tab_bar_rect(1000, 800);
    assert_eq!((tab_bar.y, tab_bar.height), (0, 72));
    let inner = chrome.pane_inner_rect(Rect::new(0, 72, 400, 300), true);
    assert_eq!((inner.x, inner.y), (4, 76));
    assert_eq!((inner.width, inner.height), (392, 292));
    let small = chrome.pane_inner_rect(Rect::new(0, 56, 1, 1), false);
    assert_eq!((small.width, small.height), (1, 1));
}

#[test]
fn custom_titlebar_shifts_tab_strip_and_content() {
    let chrome = ChromeGeometry::from_config(&UiConfig::default(), TitlebarMode::Custom, 2.0);
    assert_eq!(chrome.titlebar_height, 64);
    assert_eq!(chrome.top_height(), 136);
    let titlebar = chrome.titlebar_rect(800, 600);
    assert_eq!(
        (titlebar.x, titlebar.y, titlebar.width, titlebar.height),
        (0, 0, 800, 64)
    );
    let tab_bar = chrome.tab_bar_rect(800, 600);
    assert_eq!((tab_bar.y, tab_bar.height), (64, 72));
    let content = chrome.content_rect(800, 600);
    assert_eq!((content.y, content.height), (136, 464));
    // Short windows clamp rather than underflow the content area.
    let tiny = chrome.content_rect(10, 1);
    assert_eq!((tiny.y, tiny.height), (0, 1));
    assert_eq!(chrome.tab_bar_rect(10, 1).height, 0);
}

#[test]
fn disabled_tabs_hide_strip_and_reclaim_content_space() {
    let mut config = UiConfig::default();
    config.tabs.enabled = false;
    let chrome = ChromeGeometry::from_config(&config, TitlebarMode::Hidden, 1.0);
    assert_eq!(chrome.tab_bar_height, 0);
    assert_eq!(chrome.tab_bar_rect(640, 480).height, 0);
    assert_eq!(chrome.content_rect(640, 480).y, 0);
}

#[test]
fn hidden_mode_has_no_titlebar_but_keeps_tab_strip() {
    let chrome = ChromeGeometry::from_config(&UiConfig::default(), TitlebarMode::Hidden, 1.0);
    assert_eq!(chrome.titlebar_height, 0);
    assert_eq!(chrome.tab_bar_height, 36);
    assert_eq!(chrome.tab_bar_rect(640, 480).y, 0);
    assert_eq!(chrome.content_rect(640, 480).y, 36);
}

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
