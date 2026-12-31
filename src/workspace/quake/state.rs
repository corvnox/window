// SPDX-License-Identifier: GPL-3.0-or-later

//! Quick terminal visibility state.

use super::geometry::QuakeGeometry;
use crate::config::QuakeConfig;

/// Quick-terminal visibility state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuakeState {
    visible: bool,
    focus_on_show: bool,
    geometry: Option<QuakeGeometry>,
}

impl QuakeState {
    /// Configures the state geometry from window size and config.
    pub fn configure(&mut self, width: u32, height: u32, config: &QuakeConfig) {
        self.focus_on_show = config.focus_on_show;
        self.geometry = QuakeGeometry::compute(width, height, config);
        if !config.enabled {
            self.visible = false;
        }
    }

    /// Whether the quick terminal is visible.
    #[must_use]
    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    /// Whether showing focuses the pane.
    #[must_use]
    pub const fn focus_on_show(&self) -> bool {
        self.focus_on_show
    }

    /// Current geometry, if configured.
    #[must_use]
    pub const fn geometry(&self) -> Option<QuakeGeometry> {
        self.geometry
    }

    /// Toggles visibility when enabled; returns the new visible state.
    pub fn toggle(&mut self, enabled: bool) -> bool {
        self.visible = enabled && !self.visible;
        self.visible
    }

    /// Hits the quick terminal rectangle when visible.
    #[must_use]
    pub fn hit(&self, x: f64, y: f64) -> bool {
        self.visible && self.geometry.is_some_and(|geo| geo.hit(x, y))
    }
}
