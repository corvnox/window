// SPDX-License-Identifier: GPL-3.0-or-later

//! Surface creation, adapter fallback and initial configuration.

use std::sync::Arc;

use winit::window::Window;

use crate::error::WindowError;

use super::policy::{preferred_alpha_mode, select_surface_format};
use super::state::SurfaceState;

/// Creates the surface, requests an adapter (with software fallback) and device.
pub(crate) fn create(
    window: Arc<Window>,
    instance: &wgpu::Instance,
    width: u32,
    height: u32,
) -> Result<SurfaceState, WindowError> {
    let surface = instance
        .create_surface(window)
        .map_err(|error| WindowError::Graphics(format!("create surface: {error}")))?;
    let adapter = request_adapter(instance, &surface)?;
    let capabilities = surface.get_capabilities(&adapter);
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .map_err(|error| WindowError::Graphics(format!("request device: {error}")))?;
    let mut config = surface
        .get_default_config(&adapter, width.max(1), height.max(1))
        .ok_or_else(|| WindowError::Graphics("surface has no default configuration".to_owned()))?;
    config.format = select_surface_format(&capabilities.formats, config.format);
    let alpha_mode = preferred_alpha_mode(&capabilities.alpha_modes, config.alpha_mode);
    config.alpha_mode = alpha_mode;
    config.present_mode = wgpu::PresentMode::AutoVsync;
    surface.configure(&device, &config);

    let transparent = matches!(
        alpha_mode,
        wgpu::CompositeAlphaMode::PreMultiplied | wgpu::CompositeAlphaMode::PostMultiplied
    );
    let premultiply = alpha_mode == wgpu::CompositeAlphaMode::PreMultiplied;
    Ok(SurfaceState {
        surface,
        device,
        queue,
        config,
        transparent,
        premultiply,
    })
}

fn request_adapter(
    instance: &wgpu::Instance,
    surface: &wgpu::Surface<'_>,
) -> Result<wgpu::Adapter, WindowError> {
    let primary = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: Some(surface),
        apply_limit_buckets: false,
    }));
    if let Ok(adapter) = primary {
        return Ok(adapter);
    }
    pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: true,
        compatible_surface: Some(surface),
        apply_limit_buckets: false,
    }))
    .map_err(|fallback| {
        WindowError::Graphics(format!(
            "request adapter: {primary:?}; software fallback failed: {fallback}"
        ))
    })
}
