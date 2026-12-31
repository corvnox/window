// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only config and presenter capability accessors.

use crate::app::state::AppState;
use crate::config::WindowConfig;

impl AppState {
    /// Current applied config.
    #[must_use]
    pub fn config(&self) -> &WindowConfig {
        &self.config
    }

    /// Effective opacity the presenter is applying (1.0 when opaque fallback).
    #[must_use]
    pub fn effective_opacity(&self) -> f32 {
        self.gpu.effective_opacity()
    }

    /// Whether the presenter surface supports non-opaque compositing.
    #[must_use]
    pub fn supports_transparency(&self) -> bool {
        self.gpu.supports_transparency()
    }

    /// Whether internal glass blur is active for the applied material.
    #[must_use]
    pub fn glass_enabled(&self) -> bool {
        self.gpu.glass_enabled()
    }
}
