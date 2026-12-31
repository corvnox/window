// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility tree construction from snapshots.

use super::node::AccessibilityNode;
use super::role::Role;
use super::snapshot::A11ySnapshot;
use super::tree::AccessibilityTree;
use super::tree_extras::extra_nodes;

impl AccessibilityTree {
    /// Builds the standard window tree from a snapshot.
    ///
    /// Exactly one tab is selected when `tabs` is non-empty: the first tab
    /// marked active, or tab 0 when none is marked. Focus goes to the active
    /// tab's terminal at `active_pane` (clamped to the pane count); when the
    /// active tab has no panes, the active tab itself takes focus.
    #[must_use]
    pub fn from_snapshot(snapshot: &A11ySnapshot) -> Self {
        let active_index = snapshot
            .tabs
            .iter()
            .position(|tab| tab.active)
            .or_else(|| (!snapshot.tabs.is_empty()).then_some(0));

        let tab_nodes = snapshot.tabs.iter().enumerate().map(|(index, tab)| {
            let selected = active_index == Some(index);
            AccessibilityNode::new(format!("tab-{index}"), Role::Tab, tab.title.clone())
                .with_description(plural(tab.pane_count, "pane"))
                .with_selected(selected)
                .with_focused(selected && tab.pane_count == 0)
        });
        let tab_list = AccessibilityNode::new("tab-list", Role::TabList, "Tabs")
            .with_description(plural(snapshot.tabs.len(), "tab"))
            .with_optional_bounds(snapshot.tab_list_bounds)
            .with_children(tab_nodes);

        let mut children = vec![tab_list];
        if let Some(index) = active_index {
            let tab = &snapshot.tabs[index];
            let pane_count = tab.pane_count;
            let focused_pane = if pane_count == 0 {
                0
            } else {
                snapshot.active_pane.min(pane_count - 1)
            };
            let terminals: Vec<_> = (0..pane_count)
                .map(|pane| {
                    let title = tab.title.as_str();
                    AccessibilityNode::new(
                        format!("tab-{index}-pane-{pane}"),
                        Role::Terminal,
                        format!("{title} pane {}", pane + 1),
                    )
                    .with_description(format!("Terminal pane {} of {pane_count}", pane + 1))
                    .with_optional_bounds(snapshot.pane_bounds.get(pane).copied())
                    .with_focused(pane == focused_pane)
                })
                .collect();
            let panel = AccessibilityNode::new("tab-panel", Role::TabPanel, tab.title.clone())
                .with_description(plural(pane_count, "pane"))
                .with_optional_bounds(snapshot.content_bounds)
                .with_selected(true)
                .with_children(terminals);
            children.push(panel);
        }

        children.extend(extra_nodes(snapshot));
        let status = AccessibilityNode::new("status", Role::Status, snapshot.status_text.clone());
        children.push(status);

        let root = AccessibilityNode::new("window", Role::Window, snapshot.window_title.clone())
            .with_optional_bounds(snapshot.window_bounds)
            .with_children(children);
        Self::new(root)
    }
}

fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}
