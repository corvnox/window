// SPDX-License-Identifier: GPL-3.0-or-later

//! Public effects loading entry point.

use crate::config::EffectsConfig;

use super::effects_loader::EffectsLoader;
use super::loaded_effects::LoadedEffects;

/// Loads effects for `config`.
///
/// Returns an empty [`LoadedEffects`] without touching the filesystem when
/// effects are disabled or no shader pipeline is configured.
#[must_use]
pub fn load_effects(config: &EffectsConfig) -> LoadedEffects {
    if !config.enabled || config.shaders.is_empty() {
        return LoadedEffects::default();
    }
    EffectsLoader::from_config(config).load(&config.shaders)
}
