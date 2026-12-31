// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::ChromeGeometry;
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
