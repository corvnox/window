// SPDX-License-Identifier: GPL-3.0-or-later

//! Event-loop construction and entry point.

use winit::event_loop::EventLoop;

use crate::config::{self, ConfigReloader, ConfigWatcher};
use crate::error::WindowError;

use super::application::Application;
use super::options::AppOptions;

/// Runs the desktop event loop until the window closes.
pub fn run(options: AppOptions) -> Result<(), WindowError> {
    let config_path = options.config.clone().or_else(config::default_path);
    let mut config = config::load(config_path.as_deref())
        .map_err(|error| WindowError::Config(error.to_string()))?;
    if options.detached_tab {
        config.title = "Corvnox Terminal - Detached".to_owned();
    }
    let mut watcher = match &config_path {
        Some(path) => ConfigWatcher::new_at(path),
        None => ConfigWatcher::new(),
    };
    // Prime the fingerprint against the startup config so the first periodic
    // poll only reports real changes.
    let _ = watcher.poll();
    let reloader = ConfigReloader::new(watcher, config.clone());
    let event_loop = EventLoop::new().map_err(|error| WindowError::Winit(error.to_string()))?;
    let display = event_loop.owned_display_handle();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
        Box::new(display),
    ));
    let mut app = Application::new(options, config_path, config, instance, reloader);
    event_loop
        .run_app(&mut app)
        .map_err(|error| WindowError::Winit(error.to_string()))?;
    if let Some(error) = app.take_failure() {
        return Err(error);
    }
    Ok(())
}
