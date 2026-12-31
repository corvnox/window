// SPDX-License-Identifier: GPL-3.0-or-later

//! Opt-in bounded broadcast input target model.

// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::BroadcastConfig;
use crate::panes::PaneId;

/// Broadcast input state and pane target selection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BroadcastInput {
    enabled: bool,
    allowed: bool,
    max_panes: usize,
}

impl BroadcastInput {
    /// Builds broadcast state from `[broadcast]`; disabled by default.
    #[must_use]
    pub fn from_config(config: &BroadcastConfig) -> Self {
        Self {
            enabled: false,
            allowed: config.enabled,
            max_panes: config.max_panes.max(1),
        }
    }

    /// Whether broadcast is currently active.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Toggles broadcast when allowed by config; returns new state.
    pub fn toggle(&mut self) -> bool {
        if self.allowed {
            self.enabled = !self.enabled;
        } else {
            self.enabled = false;
        }
        self.enabled
    }

    /// Targets receiving input: all visible panes (in order) capped, with the
    /// active pane always included. Returns empty when disabled.
    #[must_use]
    pub fn targets(&self, active: PaneId, visible: &[PaneId]) -> Vec<PaneId> {
        if !self.enabled {
            return Vec::new();
        }
        let mut out = Vec::new();
        for pane in visible {
            if out.len() >= self.max_panes {
                break;
            }
            if !out.contains(pane) {
                out.push(*pane);
            }
        }
        if out.is_empty() {
            out.push(active);
        }
        out
    }

    /// Maximum panes receiving broadcast input.
    #[must_use]
    pub const fn max_panes(&self) -> usize {
        self.max_panes
    }
}
