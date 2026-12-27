// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin registry loading, active definition resolution and cycling helpers.

use corvnox_skins::{ModuleSet, SkinDefinition, SkinRegistry};

use crate::config::{self, WindowConfig};
use crate::error::WindowError;
use crate::ui::ChromeGeometry;

use super::AppState;

/// Loads the built-in plus user skin registry, logging skip/fallback warnings.
pub(crate) fn load_skins() -> SkinRegistry {
    let (registry, warnings) = config::skin::load_default_registry();
    for warning in warnings {
        eprintln!("window: {warning}");
    }
    registry
}

/// Resolves chrome geometry through `registry`, logging kitty fallback once.
pub(super) fn chrome_geometry(
    config: &WindowConfig,
    scale: f64,
    registry: &SkinRegistry,
) -> ChromeGeometry {
    let (_definition, warning) = config::skin::resolve_skin(registry, &config.ui.skin);
    if let Some(warning) = warning {
        eprintln!("window: {warning}");
    }
    ChromeGeometry::from_config_with_registry(&config.ui, config.titlebar_mode, scale, registry)
}

impl AppState {
    /// Registry of built-in and user-loaded custom skins.
    #[must_use]
    pub fn skin_registry(&self) -> &SkinRegistry {
        &self.skins
    }

    /// Resolved active skin definition (built-in or custom; kitty fallback).
    #[must_use]
    pub fn active_skin(&self) -> &SkinDefinition {
        &self.chrome.skin
    }

    /// Attached modules for the resolved active skin plus config overrides.
    pub(crate) fn resolved_modules(&self) -> ModuleSet {
        let skin = &self.chrome.skin;
        let defaults = self.skins.default_modules(&skin.name).unwrap_or_else(|| {
            corvnox_skins::default_modules_from_flags(
                skin.menu_enabled,
                skin.status_enabled,
                skin.sidebar_enabled,
            )
        });
        self.config.ui.resolved_modules_with_defaults(defaults)
    }

    /// Registered skin names in deterministic order (built-ins then custom).
    pub(crate) fn skin_names(&self) -> Vec<String> {
        self.skins
            .list()
            .iter()
            .map(|definition| definition.name.clone())
            .collect()
    }

    /// Switches to the next or previous registered skin and applies config.
    pub(crate) fn cycle_skin(&mut self, forward: bool) -> Result<(), WindowError> {
        let names = self.skin_names();
        let Some(next) = config::skin::cycle_skin_name(&self.config.ui.skin, &names, forward)
        else {
            return Ok(());
        };
        let mut config = self.config.clone();
        config.ui.skin = next;
        self.apply_config(config)
    }
}
