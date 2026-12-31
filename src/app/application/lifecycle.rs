// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-tick pumping, config reload and wake scheduling.

use std::time::Instant;

use winit::event_loop::{ActiveEventLoop, ControlFlow};

use crate::config::ReloadEvent;
use crate::error::WindowError;

use super::super::state::next_effects_wake;
use super::super::wake::{RELOAD_INTERVAL, next_wake_deadline};
use super::state::Application;

impl Application {
    pub(super) fn tick(&mut self, event_loop: &ActiveEventLoop) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        if let Err(error) = state.pump() {
            self.fail(event_loop, error);
            return;
        }
        if state.dirty || state.frames == 0 || state.cursor_animation_active() {
            state.window.request_redraw();
        }
        let now = Instant::now();
        if now >= self.next_reload {
            self.next_reload = now + RELOAD_INTERVAL;
            match self.reloader.poll() {
                ReloadEvent::Unchanged => {}
                ReloadEvent::Applied(config) => {
                    let unchanged = config == *state.config();
                    self.config = config.clone();
                    if !unchanged && let Err(error) = state.apply_config(config) {
                        self.fail(event_loop, error);
                        return;
                    }
                }
                ReloadEvent::Error {
                    message,
                    first_report,
                } => {
                    if first_report {
                        eprintln!("window: config reload failed: {message}");
                    }
                }
            }
        }
        if state.should_exit || state.smoke_done() {
            state.ws_save_restore();
            event_loop.exit();
            return;
        }
        if state.smoke_timed_out() {
            self.fail(
                event_loop,
                WindowError::Session("window smoke timed out".to_owned()),
            );
            return;
        }
        let now = Instant::now();
        let base_wake = next_wake_deadline(now, self.next_reload, state.recently_active(now));
        let (wake, redraw) = next_effects_wake(now, base_wake, state.animation_deadline());
        if redraw {
            state.window.request_redraw();
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(wake));
    }
}
