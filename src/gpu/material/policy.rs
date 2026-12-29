// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure configuration-to-material policy and effective opacity helpers.

use corvnox_platform::window_material::{
    MaterialRequest, MaterialResolution, TransparencyFallback, WindowMaterial,
};

use crate::config::{
    BackgroundMode, TransparencyFallback as ConfigTransparencyFallback, WindowConfig,
};

use super::MaterialState;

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

/// True when reduced transparency forced an opaque solid background.
#[must_use]
pub(crate) fn reduced_opaque(resolution: MaterialResolution) -> bool {
    resolution.reduced_transparency && resolution.applied == WindowMaterial::Solid
}

fn clamp_unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

fn clamp_global(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.2, 1.0)
    } else {
        1.0
    }
}

/// Effective background layer alpha used for the scene clear.
///
/// Forced to `1.0` when the surface cannot composite alpha or when reduced
/// transparency selected an opaque solid fallback.
#[must_use]
pub(crate) fn effective_background_opacity(
    requested: f32,
    resolution: MaterialResolution,
    surface_transparent: bool,
) -> f32 {
    if !surface_transparent || reduced_opaque(resolution) {
        return 1.0;
    }
    clamp_unit(requested)
}

/// Effective global opacity applied in the presentation pass.
///
/// Forced to `1.0` when the surface is opaque or when reduced transparency
/// selected an opaque solid fallback.
#[must_use]
pub(crate) fn effective_global_opacity(
    requested: f32,
    resolution: MaterialResolution,
    surface_transparent: bool,
) -> f32 {
    if !surface_transparent || reduced_opaque(resolution) {
        return 1.0;
    }
    clamp_global(requested)
}

/// Builds the single diagnostic line for a material state, if relevant.
pub(crate) fn describe_material(state: MaterialState) -> Option<String> {
    let resolution = state.resolution;
    let relevant = resolution.fallback_reason.is_some()
        || resolution.applied != WindowMaterial::Solid
        || state.glass;
    if !relevant {
        return None;
    }
    let mut line = format!(
        "window material: requested={} applied={} compositor_blur={} glass={} reduced_transparency={}",
        resolution.requested.as_str(),
        resolution.applied.as_str(),
        resolution.compositor_blur,
        state.glass,
        resolution.reduced_transparency,
    );
    if let Some(reason) = resolution.fallback_reason {
        line.push_str(&format!(" fallback={reason}"));
    }
    if let Some(hint) = resolution.hint {
        line.push_str(&format!(" hint={hint}"));
    }
    Some(line)
}

#[cfg(test)]
mod tests {
    use corvnox_platform::window_material::{Compositor, HostPlatform, PlatformInfo};

    use super::*;
    use crate::config::BackgroundMode;
    use crate::config::TransparencyFallback as ConfigTransparencyFallback;

    fn config() -> WindowConfig {
        WindowConfig::default()
    }

    fn platform_with(transparent: bool, blur: bool, reduced: bool) -> PlatformInfo {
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

    fn solid_resolution(reduced: bool) -> MaterialResolution {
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

    #[test]
    fn material_request_maps_background_blur_prefer_and_policy() {
        let mut cfg = config();
        cfg.ui.window.background = BackgroundMode::Mica;
        cfg.ui.window.blur = true;
        cfg.ui.window.transparency.respect_reduced_transparency = false;
        cfg.ui.window.transparency.fallback = ConfigTransparencyFallback::Dim;
        cfg.ui.window.transparency.prefer = Some(BackgroundMode::Blur);

        let request = material_request(&cfg);
        assert_eq!(request.requested, WindowMaterial::Mica);
        assert!(request.blur);
        assert!(!request.respect_reduced_transparency);
        assert_eq!(
            request.fallback,
            corvnox_platform::window_material::TransparencyFallback::Dim
        );
        assert_eq!(request.prefer, Some(WindowMaterial::Blur));

        cfg.ui.window.transparency.prefer = None;
        for (mode, expected) in [
            (BackgroundMode::Solid, WindowMaterial::Solid),
            (BackgroundMode::Transparent, WindowMaterial::Transparent),
            (BackgroundMode::Blur, WindowMaterial::Blur),
            (BackgroundMode::Acrylic, WindowMaterial::Acrylic),
            (BackgroundMode::Mica, WindowMaterial::Mica),
            (BackgroundMode::Vibrancy, WindowMaterial::Vibrancy),
        ] {
            cfg.ui.window.background = mode;
            assert_eq!(material_request(&cfg).requested, expected);
        }
    }

    #[test]
    fn glass_follows_material_or_explicit_blur_with_transparency() {
        let mut cfg = config();
        let blur = corvnox_platform::window_material::resolve_material(
            material_request(&cfg),
            platform_with(true, true, false),
        );
        assert!(!glass_for_config(&cfg, blur));

        cfg.ui.window.background = BackgroundMode::Blur;
        let expected = corvnox_platform::window_material::resolve_material(
            material_request(&cfg),
            platform_with(true, true, false),
        );
        assert_eq!(expected.applied, WindowMaterial::Blur);
        assert!(glass_for_config(&cfg, expected));

        // Unsupported platform blur with explicit blur=true and transparency
        // still enables internal glass over plain alpha.
        cfg.ui.window.background = BackgroundMode::Solid;
        cfg.ui.window.opacity = 0.6;
        cfg.ui.window.blur = true;
        let fallback = corvnox_platform::window_material::resolve_material(
            material_request(&cfg),
            platform_with(true, false, false),
        );
        assert_eq!(fallback.applied, WindowMaterial::Solid);
        assert!(glass_for_config(&cfg, fallback));

        // Reduced transparency disables glass for every fallback mode.
        let reduced = corvnox_platform::window_material::resolve_material(
            material_request(&cfg),
            platform_with(true, true, true),
        );
        assert!(reduced.reduced_transparency);
        assert_eq!(reduced.applied, WindowMaterial::Solid);
        assert!(!glass_for_config(&cfg, reduced));
        cfg.ui.window.transparency.fallback = ConfigTransparencyFallback::Dim;
        let reduced_dim = corvnox_platform::window_material::resolve_material(
            material_request(&cfg),
            platform_with(true, true, true),
        );
        assert!(reduced_dim.reduced_transparency);
        assert_eq!(reduced_dim.applied, WindowMaterial::Transparent);
        assert!(!glass_for_config(&cfg, reduced_dim));
    }

    #[test]
    fn transparency_hint_tracks_opacity_background_and_material() {
        let cfg = config();
        let solid = MaterialState::default().resolution;
        assert!(!window_needs_transparency(&cfg, solid));

        let mut dimmed = cfg.clone();
        dimmed.opacity = 0.5;
        assert!(window_needs_transparency(&dimmed, solid));

        let mut background_alpha = cfg.clone();
        background_alpha.ui.window.opacity = 0.5;
        assert!(window_needs_transparency(&background_alpha, solid));

        let mut blurred = cfg.clone();
        blurred.ui.window.background = BackgroundMode::Blur;
        assert!(window_needs_transparency(&blurred, solid));

        let mut non_solid_material = solid;
        non_solid_material.applied = WindowMaterial::Transparent;
        assert!(window_needs_transparency(&cfg, non_solid_material));
    }

    #[test]
    fn effective_opacities_clamp_and_respect_opaque_surface_and_reduced_fallback() {
        let solid = MaterialState::default().resolution;
        assert_eq!(effective_background_opacity(0.4, solid, true), 0.4);
        assert_eq!(effective_background_opacity(0.4, solid, false), 1.0);
        assert_eq!(effective_global_opacity(0.4, solid, true), 0.4);
        assert_eq!(effective_global_opacity(0.4, solid, false), 1.0);
        assert_eq!(effective_background_opacity(2.0, solid, true), 1.0);
        assert_eq!(effective_background_opacity(-1.0, solid, true), 0.0);
        assert_eq!(effective_background_opacity(f32::NAN, solid, true), 1.0);
        assert_eq!(effective_global_opacity(0.1, solid, true), 0.2);
        assert_eq!(effective_global_opacity(f32::NAN, solid, true), 1.0);

        let reduced = solid_resolution(true);
        assert_eq!(effective_background_opacity(0.4, reduced, true), 1.0);
        assert_eq!(effective_global_opacity(0.4, reduced, true), 1.0);

        let unsupported = solid_resolution(false);
        assert_eq!(effective_background_opacity(0.4, unsupported, true), 0.4);
        assert_eq!(effective_global_opacity(0.4, unsupported, true), 0.4);
    }

    #[test]
    fn describe_material_includes_fallback_and_hint_only_when_relevant() {
        let default = MaterialState::default();
        assert_eq!(describe_material(default), None);

        let resolved = MaterialResolution {
            requested: WindowMaterial::Mica,
            applied: WindowMaterial::Blur,
            compositor_blur: true,
            reduced_transparency: false,
            fallback_reason: Some("generic-blur-fallback"),
            hint: Some("test hint"),
        };
        let line = describe_material(MaterialState::new(resolved, true)).expect("line");
        assert!(line.contains("requested=mica"));
        assert!(line.contains("applied=blur"));
        assert!(line.contains("glass=true"));
        assert!(line.contains("fallback=generic-blur-fallback"));
        assert!(line.contains("hint=test hint"));
    }
}
