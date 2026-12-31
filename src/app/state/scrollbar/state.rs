// SPDX-License-Identifier: GPL-3.0-or-later

//! Active scrollbar construction and drag lifecycle state.

use crate::app::state::AppState;
use crate::panes::PaneId;
use crate::ui::Scrollbar;

/// Captured pointer state while dragging a pane scrollbar thumb or track.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ScrollbarDrag {
    pub(crate) pane: PaneId,
    pub(crate) grab: f64,
}

impl AppState {
    /// Scrollbar for the active pane when the normal screen has history.
    #[must_use]
    pub(crate) fn active_scrollbar(&self) -> Option<Scrollbar> {
        let tab = self.active_tab();
        let active = tab.layout.active();
        let session = tab.sessions.get(&active)?;
        let screen = session.pane().screen();
        if screen.alt_active() {
            return None;
        }
        let limit = screen.scrollback_len();
        if limit == 0 {
            return None;
        }
        let rows = usize::from(session.size().1);
        let offset = tab.scroll_offset(active).min(limit);
        let inner = self.active_pane_inner_rect()?;
        Scrollbar::new(
            inner,
            rows,
            limit,
            offset,
            self.scale,
            &self.config.ui.scrollbar,
        )
    }

    /// Whether a scrollbar drag is currently active.
    #[must_use]
    pub(crate) const fn scrollbar_dragging(&self) -> bool {
        self.scrollbar_drag.is_some()
    }

    /// Cancels an in-flight scrollbar drag, marking the chrome dirty when needed.
    pub(crate) fn cancel_scrollbar_drag(&mut self) {
        if self.scrollbar_drag.take().is_some() {
            self.dirty = true;
        }
    }
}
