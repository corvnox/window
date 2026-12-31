// SPDX-License-Identifier: GPL-3.0-or-later

//! Window focus forwarding to the active session.

use winit::event_loop::ActiveEventLoop;

use super::state::Application;

impl Application {
    pub(super) fn on_focus(&mut self, event_loop: &ActiveEventLoop, focused: bool) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        if let Err(error) = state.send_focus(focused) {
            self.fail(event_loop, error);
        }
    }
}
