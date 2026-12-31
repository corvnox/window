// SPDX-License-Identifier: GPL-3.0-or-later

//! Adapter trait and dependency-free in-memory/text bridges.

use crate::ui::accessibility::AccessibilityTree;

use super::map::map_tree;
use super::model::AtspiTree;

/// Sink that publishes mapped accessibility trees.
pub trait BridgeAdapter {
    /// Publishes one tree snapshot; returns an error message on failure.
    fn publish(&mut self, tree: &AccessibilityTree) -> Result<usize, String>;
}

/// In-memory bridge recording the latest mapped snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoryBridge {
    latest: AtspiTree,
    published: usize,
}

impl MemoryBridge {
    /// Latest published mapped tree.
    #[must_use]
    pub const fn latest(&self) -> &AtspiTree {
        &self.latest
    }

    /// Number of published snapshots.
    #[must_use]
    pub const fn published(&self) -> usize {
        self.published
    }
}

impl BridgeAdapter for MemoryBridge {
    fn publish(&mut self, tree: &AccessibilityTree) -> Result<usize, String> {
        self.latest = map_tree(tree);
        self.published = self.published.saturating_add(1);
        Ok(self.latest.len())
    }
}

/// Text bridge emitting one line per mapped node for out-of-process adapters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextBridge {
    lines: Vec<String>,
}

impl TextBridge {
    /// Emitted lines, cleared by [`Self::drain`].
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Drains emitted lines.
    pub fn drain(&mut self) -> Vec<String> {
        std::mem::take(&mut self.lines)
    }
}

impl BridgeAdapter for TextBridge {
    fn publish(&mut self, tree: &AccessibilityTree) -> Result<usize, String> {
        let mapped = map_tree(tree);
        self.lines = mapped
            .nodes
            .iter()
            .map(|node| {
                format!(
                    "{}\t{}\t{}\tfocused={}\tselected={}",
                    node.id, node.role, node.name, node.focused, node.selected
                )
            })
            .collect();
        Ok(mapped.len())
    }
}
