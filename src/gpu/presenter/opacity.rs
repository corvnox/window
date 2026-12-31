// SPDX-License-Identifier: GPL-3.0-or-later

//! Global and background opacity state and recomputation.

use corvnox_types::Rgb8;

use super::super::material::{effective_background_opacity, effective_global_opacity};
use super::state::GpuPresenter;

impl GpuPresenter {
    /// Requests the global window opacity in `0.2..=1.0`.
    ///
    /// When the surface has no transparent alpha mode the effective opacity
    /// stays `1.0` (safe opaque fallback). Changing opacity on a window created
    /// without a transparent hint stays best-effort until restart.
    pub fn set_opacity(&mut self, opacity: f32) {
        self.requested_opacity = if opacity.is_finite() {
            opacity.clamp(0.2, 1.0)
        } else {
            1.0
        };
        self.recompute_opacities();
    }

    /// Requests the background layer opacity (`ui.window.opacity`, `0..=1`).
    pub fn set_background_opacity(&mut self, opacity: f32) {
        self.background_opacity = if opacity.is_finite() {
            opacity.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.recompute_opacities();
    }

    /// Sets the theme background color used to clear the scene target.
    pub fn set_background_color(&mut self, color: Rgb8) {
        self.background = color;
    }

    /// Effective global opacity applied in the presentation pass.
    #[must_use]
    pub const fn effective_opacity(&self) -> f32 {
        self.effective_opacity
    }

    /// Effective background alpha used to clear the scene.
    #[must_use]
    pub const fn effective_background_opacity(&self) -> f32 {
        self.effective_background_opacity
    }

    /// Last requested global opacity before backend fallback.
    #[must_use]
    pub const fn requested_opacity(&self) -> f32 {
        self.requested_opacity
    }

    pub(super) fn recompute_opacities(&mut self) {
        self.effective_opacity = effective_global_opacity(
            self.requested_opacity,
            self.material.resolution,
            self.surface.transparent,
        );
        self.effective_background_opacity = effective_background_opacity(
            self.background_opacity,
            self.material.resolution,
            self.surface.transparent,
        );
        self.present_pass.set_globals(
            &self.surface.queue,
            self.effective_opacity,
            self.surface.premultiply,
        );
    }
}
