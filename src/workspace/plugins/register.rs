// SPDX-License-Identifier: GPL-3.0-or-later

//! Plugin surface registration with bounds and capability checks.

use super::model::PluginSurface;
use super::registry::PluginRegistry;
use super::sanitize::{sanitize_id, sanitize_label};

impl PluginRegistry {
    /// Registers a declarative surface after validating bounds, ids, labels
    /// and widget capabilities; returns false when rejected.
    pub fn register(&mut self, mut surface: PluginSurface) -> bool {
        if !self.enabled || self.surfaces.len() >= self.max_surfaces {
            return false;
        }
        surface.plugin = sanitize_id(&surface.plugin, 64);
        if surface.plugin.is_empty() || surface.widgets.len() > self.max_widgets {
            return false;
        }
        for widget in &mut surface.widgets {
            widget.id = sanitize_id(&widget.id, 64);
            widget.label = sanitize_label(&widget.label, 128);
            if widget.id.is_empty() || widget.label.is_empty() {
                return false;
            }
            if let Some(action) = &widget.action {
                let clean = sanitize_label(action, 64);
                if clean.is_empty() || !clean.chars().all(|ch| ch.is_ascii_alphanumeric()) {
                    return false;
                }
                widget.action = Some(clean);
            }
        }
        let duplicate = self
            .surfaces
            .iter()
            .any(|existing| existing.plugin == surface.plugin && existing.kind == surface.kind);
        if duplicate {
            return false;
        }
        self.surfaces.push(surface);
        true
    }
}
