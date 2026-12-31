// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared application state owned by the event-loop handler.

use std::path::PathBuf;
use std::time::Instant;

use winit::event_loop::ActiveEventLoop;
use winit::keyboard::ModifiersState;
use winit::window::WindowId;

use crate::config::{ConfigReloader, WindowConfig};
use crate::error::WindowError;

use super::super::options::AppOptions;
use super::super::state::AppState;
use super::super::wake::RELOAD_INTERVAL;

pub(crate) struct Application {
    pub(super) options: AppOptions,
    pub(super) config_path: Option<PathBuf>,
    pub(super) config: WindowConfig,
    pub(super) instance: wgpu::Instance,
    pub(super) state: Option<AppState>,
    pub(super) modifiers: ModifiersState,
    pub(super) failure: Option<WindowError>,
    pub(super) reloader: ConfigReloader,
    pub(super) next_reload: Instant,
}

impl Application {
    pub(crate) fn new(
        options: AppOptions,
        config_path: Option<PathBuf>,
        config: WindowConfig,
        instance: wgpu::Instance,
        reloader: ConfigReloader,
    ) -> Self {
        Self {
            options,
            config_path,
            config,
            instance,
            state: None,
            modifiers: ModifiersState::empty(),
            failure: None,
            reloader,
            next_reload: Instant::now() + RELOAD_INTERVAL,
        }
    }

    pub(super) fn fail(&mut self, event_loop: &ActiveEventLoop, error: WindowError) {
        self.failure = Some(error);
        event_loop.exit();
    }

    pub(crate) fn take_failure(&mut self) -> Option<WindowError> {
        self.failure.take()
    }

    pub(super) fn is_active_window(&self, window_id: WindowId) -> bool {
        self.state
            .as_ref()
            .is_some_and(|state| state.window.id() == window_id)
    }
}
