// SPDX-License-Identifier: GPL-3.0-or-later

use crate::panes::Rect;

use super::super::{A11yRect, A11ySnapshot, A11yTab, AccessibilityNode, Role, build};

#[test]
fn bounds_are_carried_to_the_matching_nodes() {
    let window = A11yRect::new(0, 0, 1280, 800);
    let tabs = A11yRect::new(0, 0, 1280, 28);
    let content = A11yRect::new(0, 28, 1280, 772);
    let pane_a = A11yRect::new(2, 30, 638, 768);
    let pane_b = A11yRect::new(640, 30, 638, 768);
    let snapshot = A11ySnapshot::new("Bounds", vec![A11yTab::new("Tab 1", 2, true)], "ok")
        .with_window_bounds(window)
        .with_tab_list_bounds(tabs)
        .with_content_bounds(content)
        .with_pane_bounds([pane_a, pane_b])
        .with_active_pane(1);
    let tree = build(&snapshot);

    assert_eq!(tree.root().bounds(), Some(window));
    assert_eq!(
        tree.find("tab-list").expect("tab-list").bounds(),
        Some(tabs)
    );
    assert_eq!(
        tree.find("tab-panel").expect("panel").bounds(),
        Some(content)
    );
    assert_eq!(
        tree.find("tab-0-pane-0").expect("pane 0").bounds(),
        Some(pane_a)
    );
    assert_eq!(
        tree.find("tab-0-pane-1").expect("pane 1").bounds(),
        Some(pane_b)
    );
    assert_eq!(tree.find("tab-0").expect("tab 0").bounds(), None);
    assert_eq!(tree.find("status").expect("status").bounds(), None);

    let from_panes = A11yRect::from(Rect::new(3, 4, 5, 6));
    assert_eq!(from_panes, A11yRect::new(3, 4, 5, 6));
    assert_eq!(from_panes.right(), 8);
    assert_eq!(from_panes.bottom(), 10);
    assert_eq!(A11yRect::new(u32::MAX, 0, 1, 0).right(), u32::MAX);

    let node = AccessibilityNode::new("manual", Role::Button, "Go")
        .with_description("Primary action")
        .with_bounds(from_panes)
        .with_focused(true)
        .with_selected(true)
        .with_child(
            AccessibilityNode::new("child", Role::Text, "Label")
                .with_optional_bounds(Some(A11yRect::new(1, 2, 3, 4))),
        );
    assert_eq!(node.id(), "manual");
    assert_eq!(node.role(), Role::Button);
    assert_eq!(node.name(), "Go");
    assert_eq!(node.description(), "Primary action");
    assert_eq!(node.bounds(), Some(from_panes));
    assert!(node.is_focused());
    assert!(node.is_selected());
    assert_eq!(node.children().len(), 1);
    assert_eq!(node.children()[0].bounds(), Some(A11yRect::new(1, 2, 3, 4)));
}
