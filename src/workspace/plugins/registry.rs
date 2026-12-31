// SPDX-License-Identifier: GPL-3.0-or-later

//! Registry enforcing plugin surface/widget bounds and wiring config surfaces.

use crate::config::PluginsConfig;

use super::model::{PluginSurface, SurfaceKind, SurfaceWidget, WidgetCapability};
use super::sanitize::sanitize_label;

/// Bounded registry enforcing surface/widget limits and sanitization.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PluginRegistry {
    pub(super) enabled: bool,
    pub(super) max_surfaces: usize,
    pub(super) max_widgets: usize,
    pub(super) surfaces: Vec<PluginSurface>,
}

impl PluginRegistry {
    /// Creates a registry from config with declared host-rendered surfaces.
    #[must_use]
    pub fn from_config(config: &PluginsConfig) -> Self {
        let mut registry = Self {
            enabled: config.enabled,
            max_surfaces: config.max_surfaces.max(1),
            max_widgets: config.max_widgets.max(1),
            surfaces: Vec::new(),
        };
        if !config.enabled {
            return registry;
        }
        for token in &config.surfaces {
            let Some(kind) = SurfaceKind::parse(token) else {
                continue;
            };
            let surface = PluginSurface {
                plugin: format!("host-{}", kind.as_str()),
                kind,
                widgets: vec![SurfaceWidget {
                    id: format!("{}-summary", kind.as_str()),
                    label: sanitize_label(kind.as_str(), 64),
                    action: None,
                    capability: WidgetCapability::Label,
                }],
            };
            let _ = registry.register(surface);
        }
        registry
    }

    /// Whether plugin surfaces are enabled.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Number of registered surfaces.
    #[must_use]
    pub fn len(&self) -> usize {
        self.surfaces.len()
    }

    /// Whether no surfaces are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.surfaces.is_empty()
    }

    /// Registered surfaces.
    #[must_use]
    pub fn surfaces(&self) -> &[PluginSurface] {
        &self.surfaces
    }
}
