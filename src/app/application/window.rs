// SPDX-License-Identifier: GPL-3.0-or-later

//! Winit window creation and material resolution.

use std::sync::Arc;

use corvnox_platform::window_material::MaterialResolution;
use winit::dpi::LogicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

use crate::config::{TitlebarMode, WindowConfig};
use crate::error::WindowError;
use crate::gpu::{glass_for_config, material_request, window_needs_transparency};

pub(super) struct WindowSetup {
    pub window: Arc<Window>,
    pub resolution: MaterialResolution,
    pub glass: bool,
}

pub(super) fn create(
    event_loop: &ActiveEventLoop,
    config: &WindowConfig,
) -> Result<WindowSetup, WindowError> {
    let (width, height) = config.initial_size();
    let decorations = config.titlebar_mode == TitlebarMode::Native;
    let material = material_request(config);
    let preview = corvnox_platform::window_material::resolve_material(
        material,
        crate::hosts::platform_info(),
    );
    let transparent = window_needs_transparency(config, preview);
    let attributes = Window::default_attributes()
        .with_title(config.title.clone())
        .with_inner_size(LogicalSize::new(
            f64::from(width.max(1)),
            f64::from(height.max(1)),
        ))
        .with_decorations(decorations)
        .with_transparent(transparent);
    let window = event_loop
        .create_window(attributes)
        .map_err(|error| WindowError::Winit(error.to_string()))?;
    let window = Arc::new(window);
    let resolution = crate::hosts::apply_window_material(window.as_ref(), material);
    let glass = glass_for_config(config, resolution);
    Ok(WindowSetup {
        window,
        resolution,
        glass,
    })
}
