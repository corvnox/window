// SPDX-License-Identifier: GPL-3.0-or-later

//! Parsed pipeline document model.

use crate::effects::vars::VarMap;

use super::group::Group;
use super::texture::TextureName;

/// Parsed `.pipeline` document.
#[derive(Clone, Debug, PartialEq)]
pub struct Pipeline {
    /// Declared scratch textures (metadata; the runtime always allocates all).
    pub textures: Vec<TextureName>,
    /// Top-level variables.
    pub vars: VarMap,
    /// Ordered shader groups.
    pub groups: Vec<Group>,
}

impl Pipeline {
    /// Returns the default top-level textures when `textures` is omitted.
    #[must_use]
    pub fn default_textures() -> Vec<TextureName> {
        vec![TextureName::A, TextureName::B, TextureName::Persist]
    }

    /// Effective variables for a group (top-level overridden by group vars).
    #[must_use]
    pub fn effective_vars(&self, group_index: usize) -> VarMap {
        let mut vars = self.vars.clone();
        if let Some(group) = self.groups.get(group_index) {
            for (name, value) in group.vars.iter() {
                vars.insert(name.to_owned(), value.clone());
            }
        }
        vars
    }

    /// All unique shader names referenced by any group, in first-use order.
    #[must_use]
    pub fn shader_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for group in &self.groups {
            for shader in &group.shaders {
                if !names.contains(shader) {
                    names.push(shader.clone());
                }
            }
        }
        names
    }
}
