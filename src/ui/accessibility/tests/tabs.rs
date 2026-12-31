// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::{A11ySnapshot, A11yTab, AccessibilityNode, Role, build};

#[test]
fn many_tabs_honor_flags_and_clamp_active_pane() {
    let snapshot = A11ySnapshot::new(
        "Corvnox Terminal - Tab 2",
        vec![
            A11yTab::new("Tab 1", 2, false),
            A11yTab::new("Tab 2", 3, true),
            A11yTab::new("Tab 3", 1, false),
        ],
        "3 tabs",
    )
    .with_active_pane(99);
    let tree = build(&snapshot);

    // window + tab-list + 3 tabs + tab-panel + 3 terminals + status
    assert_eq!(tree.node_count(), 10);
    assert_eq!(
        tree.find("tab-list")
            .map(|node| node.description().to_owned()),
        Some("3 tabs".to_owned())
    );

    for (index, title) in ["Tab 1", "Tab 2", "Tab 3"].iter().enumerate() {
        let tab = tree
            .find(&format!("tab-{index}"))
            .unwrap_or_else(|| panic!("missing tab-{index}"));
        assert_eq!(tab.name(), *title);
        assert_eq!(tab.is_selected(), index == 1);
        assert!(!tab.is_focused());
    }
    assert_eq!(tree.find("tab-0").expect("tab 0").description(), "2 panes");
    assert_eq!(tree.find("tab-1").expect("tab 1").description(), "3 panes");
    assert_eq!(tree.find("tab-2").expect("tab 2").description(), "1 pane");

    let panel = tree.find("tab-panel").expect("panel");
    assert_eq!(panel.name(), "Tab 2");
    assert_eq!(panel.description(), "3 panes");
    assert!(panel.is_selected());
    assert_eq!(panel.children().len(), 3);

    // Only the active tab exposes terminal nodes.
    assert!(tree.find("tab-0-pane-0").is_none());
    assert!(tree.find("tab-2-pane-0").is_none());
    for pane in 0..3 {
        let terminal = tree
            .find(&format!("tab-1-pane-{pane}"))
            .unwrap_or_else(|| panic!("missing pane {pane}"));
        assert_eq!(terminal.role(), Role::Terminal);
        assert_eq!(terminal.name(), format!("Tab 2 pane {}", pane + 1));
        assert_eq!(terminal.is_focused(), pane == 2);
    }
    assert_eq!(
        tree.focused().map(AccessibilityNode::id),
        Some("tab-1-pane-2")
    );
}
