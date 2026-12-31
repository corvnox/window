// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::{A11ySnapshot, A11yTab, AccessibilityNode, build};

#[test]
fn missing_active_flag_falls_back_to_first_tab_and_pane_zero() {
    let snapshot = A11ySnapshot::new(
        "Fallback",
        vec![
            A11yTab::new("First", 2, false),
            A11yTab::new("Second", 1, false),
        ],
        "",
    );
    let tree = build(&snapshot);
    assert!(tree.find("tab-0").expect("tab 0").is_selected());
    assert!(!tree.find("tab-1").expect("tab 1").is_selected());
    assert_eq!(
        tree.focused().map(AccessibilityNode::id),
        Some("tab-0-pane-0")
    );
    assert!(tree.find("tab-0-pane-1").is_some());
    assert!(tree.find("tab-1-pane-0").is_none());
}

#[test]
fn zero_pane_active_tab_focuses_tab_itself() {
    let snapshot = A11ySnapshot::new("Empty tab", vec![A11yTab::new("Blank", 0, true)], "");
    let tree = build(&snapshot);
    let tab = tree.find("tab-0").expect("tab 0");
    assert!(tab.is_selected());
    assert!(tab.is_focused());
    assert_eq!(tab.description(), "0 panes");
    let panel = tree.find("tab-panel").expect("panel");
    assert!(panel.children().is_empty());
    assert_eq!(panel.description(), "0 panes");
    assert_eq!(tree.focused().map(AccessibilityNode::id), Some("tab-0"));
    assert_eq!(tree.node_count(), 5);
}
