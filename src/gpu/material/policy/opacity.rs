// SPDX-License-Identifier: GPL-3.0-or-later

//! Effective opacity clamping and opaque-surface fallbacks.

use corvnox_platform::window_material::{MaterialResolution, WindowMaterial};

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
