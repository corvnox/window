// SPDX-License-Identifier: GPL-3.0-or-later

//! Diagnostic line construction for material state changes.

use corvnox_platform::window_material::WindowMaterial;

use super::super::MaterialState;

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
