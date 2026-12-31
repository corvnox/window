// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse event routing to the active pane and drag selection.

use corvnox_input::MouseEvent;

use crate::app::state::AppState;
use crate::error::WindowError;

use super::selection::{SelectionTransition, selection_transition};

impl AppState {
    /// Routes a mouse event to the active pane and updates local selection.
    ///
    /// Returns `true` when the terminal consumed the event through mouse
    /// reporting. When the terminal does not report mouse input, a left press
    /// inside the active pane starts a drag selection, motion while dragging
    /// extends it, and release finishes it.
    pub fn route_mouse(
        &mut self,
        event: &MouseEvent,
        inside_active_pane: bool,
    ) -> Result<bool, WindowError> {
        let (reported, changed, finished) = {
            let tab = self.active_tab_mut();
            let active = tab.layout.active();
            let reported = if tab.scroll_offset(active) == 0
                || tab.active_session()?.pane().screen().alt_active()
            {
                tab.active_session_mut()?.send_mouse(event)?
            } else {
                false
            };
            let mut changed = false;
            let mut finished = false;
            if !reported
                && let Some(transition) =
                    selection_transition(event, inside_active_pane, tab.selection.is_active())
            {
                match transition {
                    SelectionTransition::Begin => {
                        tab.selection_pane = active;
                        tab.selection.begin(event.position);
                        changed = true;
                    }
                    SelectionTransition::Update => {
                        tab.selection.update(event.position);
                        changed = true;
                    }
                    SelectionTransition::Finish => {
                        tab.selection.update(event.position);
                        tab.selection.finish();
                        changed = true;
                        finished = true;
                    }
                    SelectionTransition::Clear => {
                        changed = tab.selection.normalized().is_some() || tab.selection.is_active();
                        if changed {
                            tab.selection_pane = active;
                            tab.selection.clear();
                        }
                    }
                }
            }
            (reported, changed, finished)
        };
        self.touch_activity();
        if changed {
            let tab = self.active_tab_mut();
            let active = tab.layout.active();
            let previous = tab.selection_pane;
            tab.mark_dirty(active);
            if previous != active {
                tab.mark_dirty(previous);
            }
            self.dirty = true;
        }
        if finished
            && self.config.clipboard.copy_on_select
            && let Err(error) = self.copy_screen()
        {
            eprintln!("window: copy-on-select failed: {error}");
        }
        Ok(reported)
    }
}
