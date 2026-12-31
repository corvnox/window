// SPDX-License-Identifier: GPL-3.0-or-later

//! Borrowed view model and snapshot construction from live window state.

use crate::panes::{PaneId, Rect};
use crate::ui::ChromeGeometry;
use crate::ui::accessibility::{A11yRect, A11ySnapshot, A11yTab};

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
    pub controls: &'a [String],
    pub ime_status: Option<&'a str>,
    pub notifications: Option<&'a str>,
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
    let mut snapshot = snapshot.with_pane_bounds(pane_bounds);
    if !view.controls.is_empty() {
        snapshot = snapshot.with_controls(view.controls.iter().cloned());
    }
    if let Some(status) = view.ime_status {
        snapshot = snapshot.with_ime_status(status);
    }
    if let Some(summary) = view.notifications {
        snapshot = snapshot.with_notifications(summary);
    }
    snapshot
}
