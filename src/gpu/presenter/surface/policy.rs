// SPDX-License-Identifier: GPL-3.0-or-later

//! Surface alpha-mode and swapchain-format selection policy.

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
