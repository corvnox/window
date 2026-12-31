// SPDX-License-Identifier: GPL-3.0-or-later

//! GPU presenter initialization for the application window.

use std::sync::Arc;

use crate::config::WindowConfig;
use crate::error::WindowError;
use crate::gpu::{GpuPresenter, MaterialState};

use super::window::WindowSetup;

pub(super) fn build(
    instance: &wgpu::Instance,
    setup: &WindowSetup,
    config: &WindowConfig,
) -> Result<GpuPresenter, WindowError> {
    let window = Arc::clone(&setup.window);
    let size = window.inner_size();
    let mut gpu = GpuPresenter::new(window, instance, size.width, size.height)?;
    gpu.set_background_opacity(config.ui.window.opacity);
    gpu.set_opacity(config.opacity);
    gpu.set_material_state(MaterialState::new(setup.resolution, setup.glass));
    Ok(gpu)
}
