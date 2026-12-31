// SPDX-License-Identifier: GPL-3.0-or-later

//! Material request and transparency-hint tests.

use crate::config::{BackgroundMode, TransparencyFallback as ConfigTransparencyFallback};
use corvnox_platform::window_material::{TransparencyFallback, WindowMaterial};

use super::super::{material_request, window_needs_transparency};
use super::fixtures::config;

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
    assert_eq!(request.fallback, TransparencyFallback::Dim);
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
fn transparency_hint_tracks_opacity_background_and_material() {
    let cfg = config();
    let solid = crate::gpu::MaterialState::default().resolution;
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
