// SPDX-License-Identifier: GPL-3.0-or-later

//! Effects configuration validation.

use super::super::schema::WindowConfig;
use crate::config::{ConfigError, effects, is_valid_shader_name};

pub(super) fn validate(config: &WindowConfig) -> Result<(), ConfigError> {
    if config.effects.shaders.len() > effects::MAX_EFFECT_SHADERS {
        return Err(ConfigError::new(format!(
            "effects.shaders must have at most {} entries, got {}",
            effects::MAX_EFFECT_SHADERS,
            config.effects.shaders.len()
        )));
    }
    for shader in &config.effects.shaders {
        if !is_valid_shader_name(shader) {
            return Err(ConfigError::new(format!(
                "effects.shaders entry must be 1..={} chars of [A-Za-z0-9._-] without path separators or '..', got {shader:?}",
                effects::MAX_SHADER_NAME_LEN
            )));
        }
    }
    if !(1..=1000).contains(&config.effects.animation_step_ms) {
        return Err(ConfigError::new(format!(
            "effects.animation_step_ms must be in 1..=1000, got {}",
            config.effects.animation_step_ms
        )));
    }
    Ok(())
}
