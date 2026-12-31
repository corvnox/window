// SPDX-License-Identifier: GPL-3.0-or-later

use crate::ui::accessibility::{A11ySnapshot, A11yTab, Role, build};

use super::*;

#[test]
fn maps_tree_roles_parents_bounds_and_focus() {
    let snapshot = A11ySnapshot::new("Window", vec![A11yTab::new("One", 1, true)], "Ready")
        .with_controls(["Copy mode".to_owned(), "Notification center".to_owned()])
        .with_ime_status("composing あ")
        .with_notifications("2 notifications");
    let tree = build(&snapshot);
    let mapped = map_tree(&tree);
    assert_eq!(mapped.len(), tree.node_count());
    let root = mapped.find("window").expect("window");
    assert_eq!(root.role, "frame");
    assert_eq!(root.parent, None);
    assert_eq!(mapped.find("tab-list").unwrap().role, "page tab list");
    assert_eq!(
        mapped.find("tab-0").unwrap().parent.as_deref(),
        Some("tab-list")
    );
    assert_eq!(mapped.find("tab-0-pane-0").unwrap().role, "terminal");
    assert_eq!(mapped.find("control-0").unwrap().role, "push button");
    assert_eq!(mapped.find("control-0").unwrap().name, "Copy mode");
    assert_eq!(mapped.find("ime-status").unwrap().role, "label");
    assert_eq!(mapped.find("notifications").unwrap().role, "status bar");
    assert_eq!(atspi_role(Role::Dialog), "dialog");
}

#[test]
fn bridge_adapter_publishes_flat_updates() {
    let tree = build(&A11ySnapshot::new("Bridge", Vec::new(), "Idle"));
    let mut memory = MemoryBridge::default();
    assert_eq!(memory.publish(&tree), Ok(tree.node_count()));
    assert_eq!(memory.published(), 1);
    assert_eq!(memory.latest().len(), tree.node_count());
    let mut text = TextBridge::default();
    assert_eq!(text.publish(&tree), Ok(tree.node_count()));
    assert!(text.lines()[0].starts_with("window\tframe\tBridge"));
    assert_eq!(text.drain().len(), tree.node_count());
    assert!(text.drain().is_empty());
}
