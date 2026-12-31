// SPDX-License-Identifier: GPL-3.0-or-later

//! Optional accessibility nodes for controls, IME and notifications.

use super::node::AccessibilityNode;
use super::role::Role;
use super::snapshot::A11ySnapshot;

pub(super) fn extra_nodes(snapshot: &A11ySnapshot) -> Vec<AccessibilityNode> {
    let mut nodes = Vec::new();
    if !snapshot.controls.is_empty() {
        let children = snapshot
            .controls
            .iter()
            .enumerate()
            .map(|(index, label)| {
                AccessibilityNode::new(format!("control-{index}"), Role::Button, label.clone())
            })
            .collect::<Vec<_>>();
        nodes.push(
            AccessibilityNode::new("controls", Role::Toolbar, "Controls")
                .with_description(plural(snapshot.controls.len(), "control"))
                .with_children(children),
        );
    }
    if let Some(status) = &snapshot.ime_status {
        nodes.push(AccessibilityNode::new(
            "ime-status",
            Role::Text,
            status.clone(),
        ));
    }
    if let Some(summary) = &snapshot.notifications {
        nodes.push(AccessibilityNode::new(
            "notifications",
            Role::Status,
            summary.clone(),
        ));
    }
    nodes
}

fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}
