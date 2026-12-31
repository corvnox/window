// SPDX-License-Identifier: GPL-3.0-or-later

//! Committed IME text routing and composition status for accessibility.

use winit::event::Ime;
use winit::event_loop::ActiveEventLoop;

use crate::app::state::AppState;

use super::state::Application;

impl Application {
    pub(super) fn on_ime(&mut self, event_loop: &ActiveEventLoop, event: Ime) {
        let error = {
            let Some(state) = self.state.as_mut() else {
                return;
            };
            match event {
                Ime::Preedit(text, _) => {
                    let status = (!text.is_empty()).then_some(format!("composing {text}"));
                    state.ws_set_ime_status(status);
                    None
                }
                Ime::Disabled => {
                    state.ws_set_ime_status(None);
                    None
                }
                Ime::Enabled => None,
                Ime::Commit(text) => commit(state, &text),
            }
        };
        if let Some(error) = error {
            self.fail(event_loop, error);
        }
    }
}

fn commit(state: &mut AppState, text: &str) -> Option<crate::error::WindowError> {
    state.ws_set_ime_status(None);
    if state.search_open() {
        state.search_append(text);
        return None;
    }
    if state.overlay_open() {
        return None;
    }
    state.close_context_menu();
    state.send_ime_commit(text).err()
}
