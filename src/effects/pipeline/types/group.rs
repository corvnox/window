// SPDX-License-Identifier: GPL-3.0-or-later

//! Shader group model.

use crate::effects::vars::VarMap;

use super::config::AnimationConfig;
use super::texture::OutputTexture;

/// A shader group inside a pipeline.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// Shader names executed in order.
    pub shaders: Vec<String>,
    /// Group-scoped variables overriding top-level variables.
    pub vars: VarMap,
    /// Animation directives for the group.
    pub animation: AnimationConfig,
    /// Mirror the previous group's active state.
    pub attach: bool,
    /// Output texture selection.
    pub output_texture: OutputTexture,
}
