// SPDX-License-Identifier: GPL-3.0-or-later

//! Window startup: create the surface, session and GPU state.

use std::time::Instant;

use winit::event_loop::{ActiveEventLoop, ControlFlow};

use crate::error::WindowError;

use super::super::state::AppState;
use super::grid;
use super::presenter;
use super::session;
use super::state::Application;
use super::window;

impl Application {
    pub(super) fn resume(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }
        match self.start(event_loop) {
            Ok(state) => {
                self.state = Some(state);
                event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now()));
            }
            Err(error) => self.fail(event_loop, error),
        }
    }

    fn start(&mut self, event_loop: &ActiveEventLoop) -> Result<AppState, WindowError> {
        let setup = window::create(event_loop, &self.config)?;
        let geometry = grid::compute(&setup.window, &self.config);
        let session = session::spawn(&self.options, &self.config, geometry.cols, geometry.rows)?;
        let gpu = presenter::build(&self.instance, &setup, &self.config)?;
        let mut state = AppState::new_with_registry(
            setup.window,
            session,
            gpu,
            self.config.clone(),
            geometry.scale,
            self.options.smoke,
            geometry.skins,
        )?;
        state.set_config_path(self.config_path.clone());
        state.ws_restore_startup()?;
        Ok(state)
    }
}
