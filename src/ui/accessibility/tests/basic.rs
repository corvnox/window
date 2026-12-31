// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::{A11ySnapshot, AccessibilityNode, Role, build};
use super::fixtures::single_tab_snapshot;

#[test]
fn empty_snapshot_has_window_tab_list_status_and_no_tabs() {
    let snapshot = A11ySnapshot::new("Empty", Vec::new(), "Idle");
    let tree = build(&snapshot);

    let root = tree.root();
    assert_eq!(root.id(), "window");
    assert_eq!(root.role(), Role::Window);
    assert_eq!(root.name(), "Empty");
    assert_eq!(root.children().len(), 2);
    assert!(!root.is_focused());
    assert!(!root.is_selected());

    let tab_list = tree.find("tab-list").expect("tab-list node");
    assert_eq!(tab_list.role(), Role::TabList);
    assert_eq!(tab_list.name(), "Tabs");
    assert_eq!(tab_list.description(), "0 tabs");
    assert!(tab_list.children().is_empty());

    let status = tree.find("status").expect("status node");
    assert_eq!(status.role(), Role::Status);
    assert_eq!(status.name(), "Idle");

    assert!(tree.find("tab-panel").is_none());
    assert!(tree.find("tab-0").is_none());
    assert_eq!(tree.node_count(), 3);
    assert!(tree.focused().is_none());
}

#[test]
fn single_tab_selects_tab_and_focuses_its_terminal() {
    let tree = build(&single_tab_snapshot());
    assert_eq!(tree.node_count(), 6);

    let tab = tree.find("tab-0").expect("tab node");
    assert_eq!(tab.role(), Role::Tab);
    assert_eq!(tab.name(), "Tab 1");
    assert_eq!(tab.description(), "1 pane");
    assert!(tab.is_selected());
    assert!(!tab.is_focused());

    let panel = tree.find("tab-panel").expect("panel node");
    assert_eq!(panel.role(), Role::TabPanel);
    assert_eq!(panel.name(), "Tab 1");
    assert_eq!(panel.description(), "1 pane");
    assert!(panel.is_selected());
    assert_eq!(panel.children().len(), 1);

    let terminal = tree.find("tab-0-pane-0").expect("terminal node");
    assert_eq!(terminal.role(), Role::Terminal);
    assert_eq!(terminal.name(), "Tab 1 pane 1");
    assert_eq!(terminal.description(), "Terminal pane 1 of 1");
    assert!(terminal.is_focused());
    assert!(!terminal.is_selected());
    assert_eq!(terminal.children(), &[] as &[AccessibilityNode]);

    assert_eq!(
        tree.focused().map(AccessibilityNode::id),
        Some("tab-0-pane-0")
    );
    assert_eq!(
        tree.find("status").map(AccessibilityNode::name),
        Some("Ready")
    );
}
