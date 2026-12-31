// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic accessibility tree text dump.

use super::node::AccessibilityNode;

pub(super) fn dump_node(node: &AccessibilityNode, depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push_str("  ");
    }
    out.push_str(&node.id);
    out.push_str(" role=");
    out.push_str(node.role.as_str());
    out.push_str(" name=");
    out.push_str(&format!("{:?}", node.name));
    if !node.description.is_empty() {
        out.push_str(" desc=");
        out.push_str(&format!("{:?}", node.description));
    }
    out.push_str(if node.focused {
        " focused=true"
    } else {
        " focused=false"
    });
    out.push_str(if node.selected {
        " selected=true"
    } else {
        " selected=false"
    });
    if let Some(bounds) = node.bounds {
        out.push_str(&format!(
            " bounds=({},{},{},{})",
            bounds.x, bounds.y, bounds.width, bounds.height
        ));
    }
    out.push('\n');
    for child in &node.children {
        dump_node(child, depth + 1, out);
    }
}
