// SPDX-License-Identifier: GPL-3.0-or-later

//! Split ratio updates along a tree path.

use super::super::layout::{LayoutNode, PaneError, PaneLayout};
use super::split::normalize_ratio;

impl PaneLayout {
    /// Sets the first-child ratio of the split selected by `path`.
    ///
    /// Path entries walk from the root: `false` selects `first`, `true`
    /// selects `second`; an empty path targets the root split itself.
    pub fn resize(&mut self, path: &[bool], ratio: f32) -> Result<(), PaneError> {
        let ratio = normalize_ratio(ratio)?;
        let mut node = &mut self.root;
        for &right in path {
            node = match node {
                LayoutNode::Split { first, second, .. } => {
                    if right {
                        second
                    } else {
                        first
                    }
                }
                LayoutNode::Leaf(_) => return Err(PaneError::InvalidPath),
            };
        }
        match node {
            LayoutNode::Split { ratio: current, .. } => {
                *current = ratio;
                Ok(())
            }
            LayoutNode::Leaf(_) => Err(PaneError::InvalidPath),
        }
    }
}
