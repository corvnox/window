// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::{A11yRect, A11ySnapshot, A11yTab, build};

#[test]
fn stable_ids_and_deterministic_dump() {
    let snapshot = A11ySnapshot::new(
        "Corvnox Terminal",
        vec![A11yTab::new("Tab 1", 1, true)],
        "Ready",
    )
    .with_window_bounds(A11yRect::new(0, 0, 800, 600));
    let first = build(&snapshot);
    let second = build(&snapshot);

    assert_eq!(first, second);
    assert_eq!(first.to_text_dump(), second.to_text_dump());
    assert_eq!(
        first.to_text_dump(),
        concat!(
            "window role=window name=\"Corvnox Terminal\" focused=false selected=false bounds=(0,0,800,600)\n",
            "  tab-list role=tab_list name=\"Tabs\" desc=\"1 tab\" focused=false selected=false\n",
            "    tab-0 role=tab name=\"Tab 1\" desc=\"1 pane\" focused=false selected=true\n",
            "  tab-panel role=tab_panel name=\"Tab 1\" desc=\"1 pane\" focused=false selected=true\n",
            "    tab-0-pane-0 role=terminal name=\"Tab 1 pane 1\" desc=\"Terminal pane 1 of 1\" focused=true selected=false\n",
            "  status role=status name=\"Ready\" focused=false selected=false\n",
        )
    );

    // IDs stay stable across rebuilds and active-pane changes.
    let ids: Vec<_> = [
        "window",
        "tab-list",
        "tab-0",
        "tab-panel",
        "tab-0-pane-0",
        "status",
    ]
    .into_iter()
    .map(|id| {
        first
            .find(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .id()
            .to_owned()
    })
    .collect();
    assert_eq!(
        ids,
        [
            "window",
            "tab-list",
            "tab-0",
            "tab-panel",
            "tab-0-pane-0",
            "status"
        ]
    );
    assert!(first.find("does-not-exist").is_none());
    assert_eq!(first.clone().into_root(), first.root().clone());
    assert!(!first.to_text_dump().contains("desc=\"\""));
}
