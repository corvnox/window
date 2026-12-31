// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility snapshot geometry tests.

use crate::config::{TitlebarMode, UiConfig};
use crate::panes::{PaneId, Rect};
use crate::ui::ChromeGeometry;
use crate::ui::accessibility::build;

use super::snapshot::{A11yView, snapshot_from, status_text};

fn chrome(titlebar: TitlebarMode) -> ChromeGeometry {
    ChromeGeometry::from_config(&UiConfig::default(), titlebar, 1.0)
}

#[test]
fn status_text_is_compact_and_pluralizes() {
    assert_eq!(status_text(80, 24, 1, 1), "80x24 | 1 pane | 1 tab");
    assert_eq!(status_text(120, 36, 2, 3), "120x36 | 2 panes | 3 tabs");
}

#[test]
fn snapshot_tracks_tabs_active_pane_and_bounds() {
    let chrome = chrome(TitlebarMode::Custom);
    let rects = [
        (PaneId::new(1), Rect::new(0, 0, 400, 300)),
        (PaneId::new(2), Rect::new(400, 0, 400, 300)),
    ];
    let view = A11yView {
        title: "Corvnox Terminal - Tab 2",
        tabs: &[("Tab 1", 2), ("Tab 2", 2)],
        active_tab: 1,
        active_pane: 1,
        active_pane_id: PaneId::new(2),
        pane_count: 2,
        cols: 80,
        rows: 24,
        chrome,
        width: 800,
        height: 400,
        visible_rects: &rects,
        extra_status: None,
        controls: &[],
        ime_status: None,
        notifications: None,
    };
    let tree = build(&snapshot_from(&view));
    assert_eq!(tree.root().name(), "Corvnox Terminal - Tab 2");
    assert_eq!(
        tree.find("tab-1").map(|node| node.is_selected()),
        Some(true)
    );
    assert_eq!(tree.focused().map(|node| node.id()), Some("tab-1-pane-1"));
    assert_eq!(
        tree.find("status").map(|node| node.name()),
        Some("80x24 | 2 panes | 2 tabs")
    );
    let tab_list = tree.find("tab-list").expect("tab-list");
    let bounds = tab_list.bounds().expect("tab bounds");
    assert_eq!(bounds.x, 0);
    assert_eq!(bounds.y, 32);
    assert_eq!(bounds.width, 800);
    assert_eq!(bounds.height, 36);
    let pane_one = tree.find("tab-1-pane-0").expect("pane 0");
    let pane_two = tree.find("tab-1-pane-1").expect("pane 1");
    let bounds_one = pane_one.bounds().expect("pane 0 bounds");
    let bounds_two = pane_two.bounds().expect("pane 1 bounds");
    assert_eq!(bounds_one.y, 70);
    assert_eq!(bounds_two.y, 70);
    assert!(bounds_two.x > bounds_one.x);
    // Borderless default: both panes inset by the pane gap only.
    assert_eq!((bounds_one.width, bounds_one.height), (396, 296));
    assert_eq!((bounds_two.width, bounds_two.height), (396, 296));
}
