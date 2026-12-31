// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane layout items and active selection lookup.

use crate::app::state::AppState;
use crate::panes::{PaneId, Rect};
use crate::ui::Selection;

pub(crate) struct PaneItem {
    pub(crate) id: PaneId,
    pub(crate) inner: Rect,
    pub(crate) active: bool,
}

impl AppState {
    pub(crate) fn pane_items(&self, content: Rect) -> Vec<PaneItem> {
        let tab = self.active_tab();
        let active_id = tab.layout.active();
        let rects = tab.layout.visible_rects(content.width, content.height);
        let mut panes = Vec::with_capacity(rects.len());
        for (id, layout_rect) in &rects {
            let outer = Rect::new(
                layout_rect.x.saturating_add(content.x),
                layout_rect.y.saturating_add(content.y),
                layout_rect.width,
                layout_rect.height,
            );
            let active = *id == active_id;
            let inner = self.chrome.pane_inner_rect(outer, active);
            panes.push(PaneItem {
                id: *id,
                inner,
                active,
            });
        }
        panes
    }

    pub(crate) fn active_selection(&self) -> Selection {
        let tab = self.active_tab();
        tab.selection_for(tab.layout.active())
    }
}
