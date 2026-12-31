// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollbar mouse press, drag and offset application.

use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton};

use crate::app::state::AppState;
use crate::panes::PaneId;

use super::state::ScrollbarDrag;

impl AppState {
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
