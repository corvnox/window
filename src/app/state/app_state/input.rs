// SPDX-License-Identifier: GPL-3.0-or-later

//! Key, IME and focus input forwarding to pane sessions (with broadcast).

use corvnox_input::KeyEvent;

use crate::app::state::AppState;
use crate::error::WindowError;

impl AppState {
    /// Sends a mapped key event to the active pane or broadcast targets.
    pub fn send_key(&mut self, event: &KeyEvent) -> Result<(), WindowError> {
        self.reset_active_scroll();
        if let Some(targets) = self.broadcast_targets() {
            let tab = &mut self.tabs[self.active];
            for id in targets {
                if let Some(session) = tab.sessions.get_mut(&id) {
                    session.send_key(event)?;
                }
            }
        } else {
            self.active_tab_mut()
                .active_session_mut()?
                .send_key(event)?;
        }
        self.touch_activity();
        self.dirty = true;
        Ok(())
    }

    /// Sends IME committed text to the active pane or broadcast targets.
    pub fn send_ime_commit(&mut self, text: &str) -> Result<(), WindowError> {
        self.reset_active_scroll();
        if let Some(targets) = self.broadcast_targets() {
            let tab = &mut self.tabs[self.active];
            for id in targets {
                if let Some(session) = tab.sessions.get_mut(&id) {
                    session.send_ime_commit(text)?;
                }
            }
        } else {
            self.active_tab_mut()
                .active_session_mut()?
                .send_ime_commit(text)?;
        }
        self.touch_activity();
        self.dirty = true;
        Ok(())
    }

    fn broadcast_targets(&self) -> Option<Vec<crate::panes::PaneId>> {
        if !self.workspace.broadcast.is_enabled() {
            return None;
        }
        let tab = self.active_tab();
        let visible: Vec<_> = if let Some(zoom) = tab.layout.zoom() {
            vec![zoom]
        } else {
            tab.layout.panes().collect()
        };
        Some(
            self.workspace
                .broadcast
                .targets(tab.layout.active(), &visible),
        )
    }

    /// Sends focus in/out to every pane session.
    pub fn send_focus(&mut self, focused: bool) -> Result<(), WindowError> {
        for tab in &mut self.tabs {
            for session in tab.sessions.values_mut() {
                let _ = session.send_focus(focused)?;
            }
            if focused {
                tab.events.clear_attention();
            }
        }
        if focused {
            self.window.request_user_attention(None);
        } else {
            self.cancel_context_menu();
            self.cancel_scrollbar_drag();
        }
        let effect_event = if focused {
            crate::effects::Event::FocusIn
        } else {
            crate::effects::Event::FocusOut
        };
        self.emit_effect_event(&effect_event);
        self.touch_activity();
        self.dirty = true;
        Ok(())
    }
}
