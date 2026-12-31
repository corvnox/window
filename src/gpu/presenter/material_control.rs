// SPDX-License-Identifier: GPL-3.0-or-later

//! Material, glass and blur configuration on the presenter.

use super::super::material::MaterialState;
use super::state::GpuPresenter;

impl GpuPresenter {
    /// Applies a resolved platform material and its internal glass toggle.
    ///
    /// Repeated identical states do not log again; hints and fallbacks emit a
    /// single diagnostic line when they change.
    pub fn set_material_state(&mut self, state: MaterialState) {
        let changed = state != self.material;
        self.material = state;
        if let Some(line) = self.material_log.record(state) {
            eprintln!("window: {line}");
        }
        if changed {
            self.recompute_opacities();
        }
    }

    /// Returns the currently applied material state.
    #[must_use]
    pub const fn material_state(&self) -> MaterialState {
        self.material
    }

    /// Enables or disables internal glass blur while keeping the material.
    pub fn set_glass(&mut self, enabled: bool) {
        self.set_material_state(self.material.with_glass(enabled));
    }

    /// Whether internal glass blur is active (requested and surface-capable).
    #[must_use]
    pub const fn glass_enabled(&self) -> bool {
        self.material.glass && self.surface.transparent
    }

    /// Sets the number of separable blur pass pairs (`1..=2`).
    pub fn set_blur_passes(&mut self, passes: u8) {
        self.compositor.set_blur_passes(passes);
    }

    /// Current blur pass count (`1` or `2`).
    #[must_use]
    pub const fn blur_passes(&self) -> u8 {
        self.compositor.blur_passes()
    }

    /// Whether the surface can composite a non-opaque alpha channel.
    #[must_use]
    pub const fn supports_transparency(&self) -> bool {
        self.surface.transparent
    }
}
