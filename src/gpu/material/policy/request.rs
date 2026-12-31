// SPDX-License-Identifier: GPL-3.0-or-later

//! Material request mapping, glass selection and transparency-hint policy.

use corvnox_platform::window_material::{
    MaterialRequest, MaterialResolution, TransparencyFallback, WindowMaterial,
};

use crate::config::{
    BackgroundMode, TransparencyFallback as ConfigTransparencyFallback, WindowConfig,
};

const fn material_for_background(mode: BackgroundMode) -> WindowMaterial {
    match mode {
        BackgroundMode::Solid => WindowMaterial::Solid,
        BackgroundMode::Transparent => WindowMaterial::Transparent,
        BackgroundMode::Blur => WindowMaterial::Blur,
        BackgroundMode::Acrylic => WindowMaterial::Acrylic,
        BackgroundMode::Mica => WindowMaterial::Mica,
        BackgroundMode::Vibrancy => WindowMaterial::Vibrancy,
    }
}

const fn fallback_for_config(fallback: ConfigTransparencyFallback) -> TransparencyFallback {
    match fallback {
        ConfigTransparencyFallback::Solid => TransparencyFallback::Solid,
        ConfigTransparencyFallback::Dim => TransparencyFallback::Dim,
        ConfigTransparencyFallback::None => TransparencyFallback::None,
    }
}

/// Builds the portable material request described by `config.ui.window`.
#[must_use]
pub fn material_request(config: &WindowConfig) -> MaterialRequest {
    let window = &config.ui.window;
    MaterialRequest::new(material_for_background(window.background))
        .with_blur(window.blur)
        .with_respect_reduced_transparency(window.transparency.respect_reduced_transparency)
        .with_fallback(fallback_for_config(window.transparency.fallback))
        .with_prefer(window.transparency.prefer.map(material_for_background))
}

/// Whether the resolved material asks for internal glass blur.
///
/// Glass runs when the platform resolution requires compositor-grade blur
/// (`blur`, `acrylic`, `mica`, `vibrancy`) or when `ui.window.blur` is set on a
/// translucent window. A reduced-transparency solid fallback disables glass.
#[must_use]
pub fn glass_for_config(config: &WindowConfig, resolution: MaterialResolution) -> bool {
    if resolution.reduced_transparency {
        return false;
    }
    if resolution.applied.requires_compositor_blur() {
        return true;
    }
    let translucent = config.ui.window.opacity < 1.0
        || config.opacity < 1.0
        || resolution.applied != WindowMaterial::Solid;
    config.ui.window.blur && translucent
}

/// Whether the window must be created with a transparent surface hint.
///
/// Any configured background opacity below 1, global opacity below 1, a
/// non-solid background mode, or a non-solid resolved material requests the
/// transparent window hint. Platform fallbacks may still keep the framebuffer
/// opaque at present time.
#[must_use]
pub fn window_needs_transparency(config: &WindowConfig, resolution: MaterialResolution) -> bool {
    config.ui.window.opacity < 1.0
        || config.opacity < 1.0
        || config.ui.window.background != BackgroundMode::Solid
        || resolution.applied != WindowMaterial::Solid
}
