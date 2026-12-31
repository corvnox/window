// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::{A11ySnapshot, A11yTab, Role, build};

#[test]
fn many_tabs_dump_is_ordered_and_snapshot_nodes_match_accessors() {
    let snapshot = A11ySnapshot::new(
        "Many",
        vec![A11yTab::new("One", 1, false), A11yTab::new("Two", 2, true)],
        "Two active",
    )
    .with_active_pane(1);
    let tree = build(&snapshot);
    let dump = tree.to_text_dump();
    let lines: Vec<&str> = dump.lines().collect();
    assert_eq!(lines.len(), tree.node_count());
    let order: Vec<&str> = lines
        .iter()
        .map(|line| line.trim_start().split(' ').next().unwrap_or(""))
        .collect();
    assert_eq!(
        order,
        [
            "window",
            "tab-list",
            "tab-0",
            "tab-1",
            "tab-panel",
            "tab-1-pane-0",
            "tab-1-pane-1",
            "status"
        ]
    );
    assert!(lines[4].starts_with("  tab-panel "));
    assert!(lines[5].starts_with("    tab-1-pane-0 "));
    assert!(lines[6].contains("focused=true"));
    assert!(lines[3].contains("selected=true"));
    assert_eq!(tree.find("tab-1").expect("tab 1").role(), Role::Tab);
    assert_eq!(Role::Tab.as_str(), "tab");
    assert_eq!(Role::Tab.to_string(), "tab");
    assert_eq!(tree.node_count(), lines.len());
}
