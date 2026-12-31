// SPDX-License-Identifier: GPL-3.0-or-later

//! Effective opacity and material diagnostic tests.

use corvnox_platform::window_material::{MaterialResolution, WindowMaterial};

use crate::gpu::MaterialState;

use super::super::{describe_material, effective_background_opacity, effective_global_opacity};
use super::fixtures::solid_resolution;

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
