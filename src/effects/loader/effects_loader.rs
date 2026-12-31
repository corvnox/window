// SPDX-License-Identifier: GPL-3.0-or-later

//! Loader configuration and directory accessors.

use std::path::{Path, PathBuf};

use crate::config::EffectsConfig;

use super::default_dir::default_shader_dir;

/// Loads built-in and external effect pipelines from a shader directory.
#[derive(Clone, Debug)]
pub struct EffectsLoader {
    pub(super) shader_dir: Option<PathBuf>,
    pub(super) allow_user_shaders: bool,
}

impl EffectsLoader {
    /// Creates a loader with an explicit directory and permission flag.
    #[must_use]
    pub fn new(shader_dir: Option<PathBuf>, allow_user_shaders: bool) -> Self {
        Self {
            shader_dir: if allow_user_shaders { shader_dir } else { None },
            allow_user_shaders,
        }
    }

    /// Creates a loader from configuration.
    #[must_use]
    pub fn from_config(config: &EffectsConfig) -> Self {
        if !config.allow_user_shaders {
            return Self::new(None, false);
        }
        let dir = config.shader_dir.clone().or_else(default_shader_dir);
        Self::new(dir, true)
    }

    /// Effective user shader directory, if user shaders are enabled.
    #[must_use]
    pub fn shader_dir(&self) -> Option<&Path> {
        if self.allow_user_shaders {
            self.shader_dir.as_deref()
        } else {
            None
        }
    }
}
