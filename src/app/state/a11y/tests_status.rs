// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility status composition and fallback tests.

use crate::config::{TitlebarMode, UiConfig};
use crate::panes::{PaneId, Rect};
use crate::ui::ChromeGeometry;
use crate::ui::accessibility::{A11yRect, build};

use super::snapshot::{A11yView, snapshot_from};

fn chrome(titlebar: TitlebarMode) -> ChromeGeometry {
    ChromeGeometry::from_config(&UiConfig::default(), titlebar, 1.0)
}

#[test]
fn extra_status_is_appended_to_the_status_node() {
    let chrome = chrome(TitlebarMode::Custom);
    let rects = [(PaneId::new(1), Rect::new(0, 0, 100, 50))];
    let view = A11yView {
        title: "Solo",
        tabs: &[("Tab 1", 1)],
        active_tab: 0,
        active_pane: 0,
        active_pane_id: PaneId::new(1),
        pane_count: 1,
        cols: 80,
        rows: 24,
        chrome,
        width: 100,
        height: 50,
        visible_rects: &rects,
        extra_status: Some("cwd /work | exit 7"),
        controls: &[],
        ime_status: None,
        notifications: None,
    };
    let tree = build(&snapshot_from(&view));
    assert_eq!(
        tree.find("status").map(|node| node.name()),
        Some("80x24 | 1 pane | 1 tab | cwd /work | exit 7")
    );
}
#[test]
fn snapshot_without_tab_strip_and_with_tab_focus_fallback() {
    let mut chrome = chrome(TitlebarMode::Hidden);
    chrome.tab_bar_height = 0;
    let rects = [(PaneId::new(1), Rect::new(0, 0, 100, 50))];
    let view = A11yView {
        title: "Solo",
        tabs: &[("Tab 1", 1)],
        active_tab: 0,
        active_pane: 0,
        active_pane_id: PaneId::new(1),
        pane_count: 1,
        cols: 10,
        rows: 5,
        chrome: chrome.clone(),
        width: 100,
        height: 50,
        visible_rects: &rects,
        extra_status: None,
        controls: &[],
        ime_status: None,
        notifications: None,
    };
    let snapshot = snapshot_from(&view);
    assert_eq!(snapshot.tab_list_bounds, None);
    let tree = build(&snapshot);
    assert_eq!(tree.focused().map(|node| node.id()), Some("tab-0-pane-0"));
    assert_eq!(
        tree.find("tab-panel").and_then(|node| node.bounds()),
        Some(A11yRect::new(0, 0, 100, 50))
    );

    let empty_view = A11yView {
        title: "Empty",
        tabs: &[],
        active_tab: 0,
        active_pane: 0,
        active_pane_id: PaneId::new(1),
        pane_count: 0,
        cols: 1,
        rows: 1,
        chrome,
        width: 10,
        height: 10,
        visible_rects: &[],
        extra_status: None,
        controls: &[],
        ime_status: None,
        notifications: None,
    };
    let empty = build(&snapshot_from(&empty_view));
    assert!(empty.find("tab-panel").is_none());
    assert_eq!(
        empty.find("status").map(|node| node.name()),
        Some("1x1 | 0 panes | 0 tabs")
    );
}
