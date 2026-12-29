// SPDX-License-Identifier: GPL-3.0-or-later

//! wgpu surface, adapter/device selection and alpha-mode policy.

use std::sync::Arc;

use winit::window::Window;

use crate::error::WindowError;

/// Owned wgpu surface plus device/queue and resolved configuration.
pub(crate) struct SurfaceState {
    pub(crate) surface: wgpu::Surface<'static>,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(crate) config: wgpu::SurfaceConfiguration,
    pub(crate) transparent: bool,
    pub(crate) premultiply: bool,
}

impl SurfaceState {
    /// Reconfigures the swapchain for a new window size.
    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        let width = width.max(1);
        let height = height.max(1);
        if self.config.width == width && self.config.height == height {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.reconfigure();
    }

    /// Reconfigures the surface with the current configuration (outdated/lost).
    pub(crate) fn reconfigure(&self) {
        self.surface.configure(&self.device, &self.config);
    }
}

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
    // Explicit present-mode policy: AutoVsync resolves to FIFO-equivalent
    // vsync, avoiding tearing and idle busy-loops. Low-latency tearing modes
    // stay opt-in outside this configuration.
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

/// Chooses a non-opaque alpha mode when the surface supports one.
///
/// Wayland/Linux compositors (Hyprland, KWin) honor premultiplied alpha most
/// reliably, so `PreMultiplied` is preferred before `PostMultiplied`. `Inherit`
/// is kept ahead of the backend default only when no explicit transparent mode
/// exists; without a transparent-capable mode the presenter forces an opaque
/// framebuffer.
pub(crate) fn preferred_alpha_mode(
    supported: &[wgpu::CompositeAlphaMode],
    default: wgpu::CompositeAlphaMode,
) -> wgpu::CompositeAlphaMode {
    use wgpu::CompositeAlphaMode as Mode;
    if supported.contains(&Mode::PreMultiplied) {
        Mode::PreMultiplied
    } else if supported.contains(&Mode::PostMultiplied) {
        Mode::PostMultiplied
    } else if supported.contains(&Mode::Inherit) {
        Mode::Inherit
    } else {
        default
    }
}

/// Whether a texture format applies sRGB encoding on write.
#[must_use]
pub(crate) const fn is_srgb_format(format: wgpu::TextureFormat) -> bool {
    matches!(
        format,
        wgpu::TextureFormat::Rgba8UnormSrgb | wgpu::TextureFormat::Bgra8UnormSrgb
    )
}

/// Prefers an sRGB swapchain format so the linear offscreen scene is encoded
/// by hardware; falls back to the backend default when none is offered.
pub(crate) fn select_surface_format(
    formats: &[wgpu::TextureFormat],
    default: wgpu::TextureFormat,
) -> wgpu::TextureFormat {
    formats
        .iter()
        .copied()
        .find(|format| is_srgb_format(*format))
        .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_mode_prefers_premultiplied_then_postmultiplied_then_inherit() {
        use wgpu::CompositeAlphaMode as Mode;
        let opaque = Mode::Opaque;
        assert_eq!(
            preferred_alpha_mode(
                &[Mode::Opaque, Mode::PostMultiplied, Mode::PreMultiplied],
                opaque
            ),
            Mode::PreMultiplied
        );
        assert_eq!(
            preferred_alpha_mode(&[Mode::Opaque, Mode::PostMultiplied], opaque),
            Mode::PostMultiplied
        );
        assert_eq!(
            preferred_alpha_mode(&[Mode::Opaque, Mode::Inherit], opaque),
            Mode::Inherit
        );
        assert_eq!(preferred_alpha_mode(&[Mode::Opaque], opaque), Mode::Opaque);
        assert_eq!(preferred_alpha_mode(&[], Mode::Auto), Mode::Auto);
    }

    #[test]
    fn surface_format_prefers_srgb_variants() {
        use wgpu::TextureFormat as Format;
        assert_eq!(
            select_surface_format(
                &[Format::Bgra8Unorm, Format::Bgra8UnormSrgb],
                Format::Bgra8Unorm
            ),
            Format::Bgra8UnormSrgb
        );
        assert_eq!(
            select_surface_format(&[Format::Rgba8Unorm], Format::Bgra8Unorm),
            Format::Bgra8Unorm
        );
        assert!(is_srgb_format(Format::Rgba8UnormSrgb));
        assert!(!is_srgb_format(Format::Bgra8Unorm));
    }
}
