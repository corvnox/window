// SPDX-License-Identifier: GPL-3.0-or-later

//! Active-pane scrollbar hit testing and drag state.
//!
//! Geometry adapted from the `lnn882700-code` window contribution.

use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton};

use crate::panes::PaneId;
use crate::ui::Scrollbar;

use super::AppState;

/// Captured pointer state while dragging a pane scrollbar thumb or track.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ScrollbarDrag {
    pub(super) pane: PaneId,
    pub(super) grab: f64,
}

impl AppState {
    /// Scrollbar for the active pane when the normal screen has history.
    #[must_use]
    pub(super) fn active_scrollbar(&self) -> Option<Scrollbar> {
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
    pub(super) const fn scrollbar_dragging(&self) -> bool {
        self.scrollbar_drag.is_some()
    }

    /// Cancels an in-flight scrollbar drag, marking the chrome dirty when needed.
    pub(super) fn cancel_scrollbar_drag(&mut self) {
        if self.scrollbar_drag.take().is_some() {
            self.dirty = true;
        }
    }

    /// Handles a left mouse press/release on the active pane scrollbar.
    ///
    /// Returns `true` when the scrollbar consumed the event so selection and
    /// terminal mouse reporting do not see it.
    pub(crate) fn handle_scrollbar_mouse(
        &mut self,
        button: MouseButton,
        state: ElementState,
    ) -> bool {
        if button != MouseButton::Left {
            return false;
        }
        match state {
            ElementState::Pressed => {
                let position = self.cursor;
                let Some(bar) = self.active_scrollbar() else {
                    return false;
                };
                let Some((grab, jump)) = bar.begin_drag(position.x, position.y) else {
                    return false;
                };
                let pane = self.active_tab().layout.active();
                self.scrollbar_drag = Some(ScrollbarDrag { pane, grab });
                if let Some(offset) = jump {
                    self.apply_scrollbar_offset(pane, offset);
                }
                self.dirty = true;
                self.touch_activity();
                true
            }
            ElementState::Released => {
                if self.scrollbar_drag.take().is_some() {
                    self.dirty = true;
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Continues a scrollbar drag for a pointer position; consumes motion while dragging.
    pub(crate) fn drag_scrollbar(&mut self, position: PhysicalPosition<f64>) -> bool {
        let Some(drag) = self.scrollbar_drag else {
            return false;
        };
        let active_pane = self.active_tab().layout.active();
        if drag.pane != active_pane {
            self.cancel_scrollbar_drag();
            return true;
        }
        let Some(bar) = self.active_scrollbar() else {
            self.cancel_scrollbar_drag();
            return true;
        };
        if let Some(offset) = bar.offset_at(position.y, drag.grab) {
            self.apply_scrollbar_offset(drag.pane, offset);
        }
        true
    }

    fn apply_scrollbar_offset(&mut self, pane: PaneId, offset: usize) -> bool {
        let tab = self.active_tab_mut();
        let current = tab.scroll_offset(pane);
        if offset == current {
            tab.wheel_remainders.remove(&pane);
            return false;
        }
        tab.set_scroll_offset(pane, offset);
        tab.wheel_remainders.remove(&pane);
        tab.clear_selection();
        tab.mark_dirty(pane);
        self.dirty = true;
        self.touch_activity();
        true
    }
}
