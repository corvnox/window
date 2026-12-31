// SPDX-License-Identifier: GPL-3.0-or-later

//! Live material and glass state applied by the presenter.

use corvnox_platform::window_material::{MaterialResolution, WindowMaterial};

/// Live material and glass state applied by the presenter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MaterialState {
    /// Platform resolution: applied material, blur ownership, hint, fallback.
    pub resolution: MaterialResolution,
    /// Whether internal wgpu glass blur is enabled for translucent chrome.
    pub glass: bool,
}

impl MaterialState {
    /// Creates a material state from a resolution and glass toggle.
    #[must_use]
    pub const fn new(resolution: MaterialResolution, glass: bool) -> Self {
        Self { resolution, glass }
    }

    /// Returns the same state with the internal glass toggle replaced.
    #[must_use]
    pub const fn with_glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    /// Material actually applied by the platform adapter.
    #[must_use]
    pub const fn applied(&self) -> WindowMaterial {
        self.resolution.applied
    }

    /// Whether internal glass blur was requested.
    #[must_use]
    pub const fn glass_requested(&self) -> bool {
        self.glass
    }
}

impl Default for MaterialState {
    fn default() -> Self {
        Self {
            resolution: MaterialResolution {
                requested: WindowMaterial::Solid,
                applied: WindowMaterial::Solid,
                compositor_blur: false,
                reduced_transparency: false,
                fallback_reason: None,
                hint: None,
            },
            glass: false,
        }
    }
}
