// SPDX-License-Identifier: GPL-3.0-or-later

//! Mapping from internal accessibility trees to flat AT-SPI updates.

use crate::ui::accessibility::{AccessibilityNode, AccessibilityTree};

use super::model::{AtspiNode, AtspiTree};
use super::role::atspi_role;

/// Maps an accessibility tree in deterministic pre-order.
#[must_use]
pub fn map_tree(tree: &AccessibilityTree) -> AtspiTree {
    let mut out = AtspiTree::default();
    collect(tree.root(), None, &mut out);
    out
}

fn collect(node: &AccessibilityNode, parent: Option<&str>, out: &mut AtspiTree) {
    out.nodes.push(AtspiNode {
        id: node.id.clone(),
        role: atspi_role(node.role).to_owned(),
        name: node.name.clone(),
        description: node.description.clone(),
        bounds: node.bounds,
        focused: node.focused,
        selected: node.selected,
        parent: parent.map(str::to_owned),
    });
    for child in &node.children {
        collect(child, Some(node.id.as_str()), out);
    }
}
