// SPDX-License-Identifier: GPL-3.0-or-later

//! Visual effects schema (`[effects]`): shader pipeline selection and timing.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Maximum number of configured shader pipeline names.
pub const MAX_EFFECT_SHADERS: usize = 16;
/// Maximum length of a single shader pipeline name.
pub const MAX_SHADER_NAME_LEN: usize = 64;

/// Post-processing effects configuration (`[effects]`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EffectsConfig {
    /// Enable post-processing effects.
    pub enabled: bool,
    /// Ordered shader pipeline names (built-in or external).
    pub shaders: Vec<String>,
    /// Optional user shader directory; `None` uses the runtime XDG default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shader_dir: Option<PathBuf>,
    /// Allow shader pipelines loaded from the user directory.
    pub allow_user_shaders: bool,
    /// Animation frame step in milliseconds (`1..=1000`).
    pub animation_step_ms: u32,
}

impl Default for EffectsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            shaders: Vec::new(),
            shader_dir: None,
            allow_user_shaders: true,
            animation_step_ms: 8,
        }
    }
}

/// Checks that a shader pipeline name is a safe single path-free token.
#[must_use]
pub fn is_valid_shader_name(name: &str) -> bool {
    let len = name.chars().count();
    if len == 0 || len > MAX_SHADER_NAME_LEN {
        return false;
    }
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return false;
    }
    name.bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}
