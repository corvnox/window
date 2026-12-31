// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared fixtures for material policy tests.

use corvnox_platform::window_material::{
    Compositor, HostPlatform, MaterialResolution, PlatformInfo, WindowMaterial,
};

use crate::config::WindowConfig;

pub(super) fn config() -> WindowConfig {
    WindowConfig::default()
}

pub(super) fn platform_with(transparent: bool, blur: bool, reduced: bool) -> PlatformInfo {
    PlatformInfo {
        host: HostPlatform::Linux,
        compositor: Compositor::Hyprland,
        compositor_blur: blur,
        supports_transparent: transparent,
        supports_blur: blur,
        supports_acrylic: false,
        supports_mica: false,
        supports_vibrancy: false,
        reduced_transparency: reduced,
        hint: Some("test hint"),
    }
}

pub(super) fn solid_resolution(reduced: bool) -> MaterialResolution {
    MaterialResolution {
        requested: WindowMaterial::Blur,
        applied: WindowMaterial::Solid,
        compositor_blur: false,
        reduced_transparency: reduced,
        fallback_reason: if reduced {
            Some("reduced-transparency")
        } else {
            Some("blur-unsupported")
        },
        hint: Some("test hint"),
    }
}
