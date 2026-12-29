// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility snapshot/tree built from live tabs, panes and status.

use crate::panes::{PaneId, Rect};
use crate::ui::ChromeGeometry;
use crate::ui::accessibility::{A11yRect, A11ySnapshot, A11yTab, AccessibilityTree, build};

use super::AppState;
use super::events;

/// Borrowed pieces needed to build an accessibility snapshot.
pub(crate) struct A11yView<'a> {
    pub title: &'a str,
    pub tabs: &'a [(&'a str, usize)],
    pub active_tab: usize,
    pub active_pane: usize,
    pub active_pane_id: PaneId,
    pub pane_count: usize,
    pub cols: usize,
    pub rows: usize,
    pub chrome: ChromeGeometry,
    pub width: u32,
    pub height: u32,
    pub visible_rects: &'a [(PaneId, Rect)],
    pub extra_status: Option<&'a str>,
}

pub(crate) fn status_text(cols: usize, rows: usize, panes: usize, tabs: usize) -> String {
    let pane_suffix = if panes == 1 { "" } else { "s" };
    let tab_suffix = if tabs == 1 { "" } else { "s" };
    format!("{cols}x{rows} | {panes} pane{pane_suffix} | {tabs} tab{tab_suffix}")
}

pub(crate) fn snapshot_from(view: &A11yView<'_>) -> A11ySnapshot {
    let tabs: Vec<A11yTab> = view
        .tabs
        .iter()
        .enumerate()
        .map(|(index, (title, pane_count))| {
            A11yTab::new(*title, *pane_count, index == view.active_tab)
        })
        .collect();
    let content = view.chrome.content_rect(view.width, view.height);
    let mut status = status_text(view.cols, view.rows, view.pane_count, view.tabs.len());
    if let Some(extra) = view.extra_status.filter(|extra| !extra.is_empty()) {
        status.push_str(" | ");
        status.push_str(extra);
    }
    let mut snapshot = A11ySnapshot::new(view.title, tabs, status)
        .with_active_pane(view.active_pane)
        .with_window_bounds(A11yRect::new(0, 0, view.width, view.height))
        .with_content_bounds(A11yRect::from(content));
    if view.chrome.tab_bar_height > 0 {
        let bar = view.chrome.tab_bar_rect(view.width, view.height);
        snapshot = snapshot.with_tab_list_bounds(A11yRect::from(bar));
    }
    let pane_bounds: Vec<A11yRect> = view
        .visible_rects
        .iter()
        .map(|(id, layout_rect)| {
            let outer = Rect::new(
                layout_rect.x.saturating_add(content.x),
                layout_rect.y.saturating_add(content.y),
                layout_rect.width,
                layout_rect.height,
            );
            A11yRect::from(
                view.chrome
                    .pane_inner_rect(outer, *id == view.active_pane_id),
            )
        })
        .collect();
    snapshot.with_pane_bounds(pane_bounds)
}

impl AppState {
    /// Builds an accessibility snapshot of the current window contents.
    #[must_use]
    pub fn a11y_snapshot(&self) -> A11ySnapshot {
        let size = self.window.inner_size();
        let tab = self.active_tab();
        let pane_ids: Vec<PaneId> = tab.layout.panes().collect();
        let active_pane_id = tab.layout.active();
        let active_pane = pane_ids
            .iter()
            .position(|id| *id == active_pane_id)
            .unwrap_or(0);
        let title = self.window_title();
        let meta: Vec<(&str, usize)> = self
            .tabs
            .iter()
            .map(|entry| (entry.title.as_str(), entry.sessions.len()))
            .collect();
        let content = self.chrome.content_rect(size.width, size.height);
        let visible_rects = tab.layout.visible_rects(content.width, content.height);
        let extra_status = events::a11y_details(&tab.events, active_pane_id);
        let (cols, rows) = self.grid_size();
        let view = A11yView {
            title: &title,
            tabs: &meta,
            active_tab: self.active,
            active_pane,
            active_pane_id,
            pane_count: pane_ids.len(),
            cols,
            rows,
            chrome: self.chrome.clone(),
            width: size.width,
            height: size.height,
            visible_rects: &visible_rects,
            extra_status: extra_status.as_deref(),
        };
        snapshot_from(&view)
    }

    /// Builds the deterministic accessibility tree for the current window.
    #[must_use]
    pub fn a11y_tree(&self) -> AccessibilityTree {
        build(&self.a11y_snapshot())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{TitlebarMode, UiConfig};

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
        assert_eq!(bounds.height, 28);
        let pane_one = tree.find("tab-1-pane-0").expect("pane 0");
        let pane_two = tree.find("tab-1-pane-1").expect("pane 1");
        let bounds_one = pane_one.bounds().expect("pane 0 bounds");
        let bounds_two = pane_two.bounds().expect("pane 1 bounds");
        assert_eq!(bounds_one.y, 62);
        assert_eq!(bounds_two.y, 62);
        assert!(bounds_two.x > bounds_one.x);
        // Borderless default: both panes inset by the pane gap only.
        assert_eq!((bounds_one.width, bounds_one.height), (396, 296));
        assert_eq!((bounds_two.width, bounds_two.height), (396, 296));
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
        };
        let empty = build(&snapshot_from(&empty_view));
        assert!(empty.find("tab-panel").is_none());
        assert_eq!(
            empty.find("status").map(|node| node.name()),
            Some("1x1 | 0 panes | 0 tabs")
        );
    }
}
