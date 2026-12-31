// SPDX-License-Identifier: GPL-3.0-or-later

//! Chain accessors.

use super::effect_chain::EffectChain;

impl EffectChain {
    /// Target texture format supplied at construction.
    #[must_use]
    pub const fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Current offscreen width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Current offscreen height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Default animation step used for pipelines without `animation_step`.
    #[must_use]
    pub const fn default_step_ms(&self) -> u32 {
        self.default_step_ms
    }

    /// Warnings generated while compiling shaders.
    #[must_use]
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }
}
