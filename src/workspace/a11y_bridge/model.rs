// SPDX-License-Identifier: GPL-3.0-or-later

//! AT-SPI-oriented flat node/tree models.

use crate::ui::accessibility::A11yRect;

/// One flat AT-SPI-style node mapped from the internal accessibility tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtspiNode {
    /// Stable accessible object id/name.
    pub id: String,
    /// AT-SPI role token (`window`, `page tab list`, `terminal`, ...).
    pub role: String,
    /// Accessible name.
    pub name: String,
    /// Accessible description.
    pub description: String,
    /// Pixel bounds, when known.
    pub bounds: Option<A11yRect>,
    /// Keyboard focus state.
    pub focused: bool,
    /// Selection state.
    pub selected: bool,
    /// Parent node id, when nested.
    pub parent: Option<String>,
}

/// Flat AT-SPI-style tree snapshot in pre-order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AtspiTree {
    /// All mapped nodes in deterministic pre-order.
    pub nodes: Vec<AtspiNode>,
}

impl AtspiTree {
    /// Finds the first node with `id`.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&AtspiNode> {
        self.nodes.iter().find(|node| node.id == id)
    }

    /// Number of mapped nodes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether no nodes exist.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}
