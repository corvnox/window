// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure accessibility tree model for the Linux AT-SPI bridge.
//!
//! [`AccessibilityTree`] is a deterministic snapshot of the window contents:
//! window, tab list, selected tab panel with terminal panes, and status line.
//! It owns strings and geometry only, performs no I/O and can be rebuilt from
//! an [`A11ySnapshot`] on every change. Node ids are derived from structural
//! positions and stay stable across rebuilds of the same snapshot, so an
//! AT-SPI adapter can map them to accessible objects.

use std::fmt;

/// Rectangle in non-negative window pixels, with the origin at the top-left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct A11yRect {
    /// Left edge in pixels.
    pub x: u32,
    /// Top edge in pixels.
    pub y: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl A11yRect {
    /// Creates a rectangle from position and size in pixels.
    #[must_use]
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Right edge (`x + width`, saturating).
    #[must_use]
    pub const fn right(&self) -> u32 {
        self.x.saturating_add(self.width)
    }

    /// Bottom edge (`y + height`, saturating).
    #[must_use]
    pub const fn bottom(&self) -> u32 {
        self.y.saturating_add(self.height)
    }
}

impl From<crate::panes::Rect> for A11yRect {
    fn from(rect: crate::panes::Rect) -> Self {
        Self::new(rect.x, rect.y, rect.width, rect.height)
    }
}

/// Semantic role of an accessibility node, mapped to an AT-SPI role later.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// Top-level application window.
    Window,
    /// Grouping container without direct interaction.
    Panel,
    /// Related controls grouped together.
    Group,
    /// Container for selectable tabs.
    TabList,
    /// One selectable tab.
    Tab,
    /// Content panel controlled by the selected tab.
    TabPanel,
    /// Terminal emulator surface receiving keyboard input.
    Terminal,
    /// Read-only text block.
    Text,
    /// Status line describing window state.
    Status,
    /// Modal or non-modal dialog.
    Dialog,
    /// Push button.
    Button,
    /// Toggleable check box.
    CheckBox,
    /// Mutually exclusive radio button.
    RadioButton,
    /// Menu container.
    Menu,
    /// Single menu entry.
    MenuItem,
    /// Toolbar container.
    Toolbar,
}

impl Role {
    /// Lowercase stable token used in text dumps and role mapping.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Window => "window",
            Self::Panel => "panel",
            Self::Group => "group",
            Self::TabList => "tab_list",
            Self::Tab => "tab",
            Self::TabPanel => "tab_panel",
            Self::Terminal => "terminal",
            Self::Text => "text",
            Self::Status => "status",
            Self::Dialog => "dialog",
            Self::Button => "button",
            Self::CheckBox => "check_box",
            Self::RadioButton => "radio_button",
            Self::Menu => "menu",
            Self::MenuItem => "menu_item",
            Self::Toolbar => "toolbar",
        }
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One node of the accessibility tree.
///
/// IDs are deterministic structural names such as `window`, `tab-list`,
/// `tab-0`, `tab-panel`, `tab-0-pane-0` and `status`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessibilityNode {
    /// Stable node identifier.
    pub id: String,
    /// Semantic role.
    pub role: Role,
    /// Accessible name announced by assistive technology.
    pub name: String,
    /// Longer description or state summary; may be empty.
    pub description: String,
    /// Bounds in window pixels, when known.
    pub bounds: Option<A11yRect>,
    /// Whether the node currently holds keyboard focus.
    pub focused: bool,
    /// Whether the node is the selected tab or panel.
    pub selected: bool,
    /// Child nodes in deterministic presentation order.
    pub children: Vec<AccessibilityNode>,
}

impl AccessibilityNode {
    /// Creates an empty leaf node.
    #[must_use]
    pub fn new(id: impl Into<String>, role: Role, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            role,
            name: name.into(),
            description: String::new(),
            bounds: None,
            focused: false,
            selected: false,
            children: Vec::new(),
        }
    }

    /// Sets the description text.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Sets the node bounds.
    #[must_use]
    pub const fn with_bounds(mut self, bounds: A11yRect) -> Self {
        self.bounds = Some(bounds);
        self
    }

    /// Sets or clears the node bounds.
    #[must_use]
    pub const fn with_optional_bounds(mut self, bounds: Option<A11yRect>) -> Self {
        self.bounds = bounds;
        self
    }

    /// Sets the focused flag.
    #[must_use]
    pub const fn with_focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Sets the selected flag.
    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Appends one child node.
    #[must_use]
    pub fn with_child(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }

    /// Appends child nodes in iteration order.
    #[must_use]
    pub fn with_children(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        self.children.extend(children);
        self
    }

    /// Stable node identifier.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Semantic role.
    #[must_use]
    pub const fn role(&self) -> Role {
        self.role
    }

    /// Accessible name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Description text.
    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Bounds in window pixels, when known.
    #[must_use]
    pub const fn bounds(&self) -> Option<A11yRect> {
        self.bounds
    }

    /// Whether the node holds keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Whether the node is selected.
    #[must_use]
    pub const fn is_selected(&self) -> bool {
        self.selected
    }

    /// Child nodes in presentation order.
    #[must_use]
    pub fn children(&self) -> &[Self] {
        &self.children
    }

    fn find_node(&self, id: &str) -> Option<&Self> {
        if self.id == id {
            return Some(self);
        }
        self.children.iter().find_map(|child| child.find_node(id))
    }

    fn focused_node(&self) -> Option<&Self> {
        if self.focused {
            return Some(self);
        }
        self.children.iter().find_map(Self::focused_node)
    }

    fn count_nodes(&self) -> usize {
        1 + self.children.iter().map(Self::count_nodes).sum::<usize>()
    }
}

/// Tab entry in an [`A11ySnapshot`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct A11yTab {
    /// Visible tab title.
    pub title: String,
    /// Number of pane splits inside the tab.
    pub pane_count: usize,
    /// Whether the tab is active in the snapshot.
    pub active: bool,
}

impl A11yTab {
    /// Creates a tab entry.
    #[must_use]
    pub fn new(title: impl Into<String>, pane_count: usize, active: bool) -> Self {
        Self {
            title: title.into(),
            pane_count,
            active,
        }
    }

    /// Visible tab title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Number of pane splits inside the tab.
    #[must_use]
    pub const fn pane_count(&self) -> usize {
        self.pane_count
    }

    /// Whether the tab is active.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
    }
}

/// Input required to build an [`AccessibilityTree`].
///
/// Owned data keeps the tree independent from the running app state. Use
/// [`A11ySnapshot::new`] and the `with_*` builders for optional focus and
/// geometry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct A11ySnapshot {
    /// Window title announced for the root node.
    pub window_title: String,
    /// Tabs in strip order.
    pub tabs: Vec<A11yTab>,
    /// Text of the status line; may be empty.
    pub status_text: String,
    /// Focused pane index inside the active tab (clamped to its pane count).
    pub active_pane: usize,
    /// Window bounds in pixels, when known.
    pub window_bounds: Option<A11yRect>,
    /// Tab strip bounds in pixels, when known.
    pub tab_list_bounds: Option<A11yRect>,
    /// Active tab-panel content bounds in pixels, when known.
    pub content_bounds: Option<A11yRect>,
    /// Bounds for the active tab's panes in pane order.
    pub pane_bounds: Vec<A11yRect>,
}

impl A11ySnapshot {
    /// Creates a snapshot with no optional geometry and focus on pane 0.
    #[must_use]
    pub fn new(
        window_title: impl Into<String>,
        tabs: Vec<A11yTab>,
        status_text: impl Into<String>,
    ) -> Self {
        Self {
            window_title: window_title.into(),
            tabs,
            status_text: status_text.into(),
            ..Self::default()
        }
    }

    /// Sets the focused pane index of the active tab.
    #[must_use]
    pub const fn with_active_pane(mut self, active_pane: usize) -> Self {
        self.active_pane = active_pane;
        self
    }

    /// Sets the window bounds.
    #[must_use]
    pub const fn with_window_bounds(mut self, bounds: A11yRect) -> Self {
        self.window_bounds = Some(bounds);
        self
    }

    /// Sets the tab strip bounds.
    #[must_use]
    pub const fn with_tab_list_bounds(mut self, bounds: A11yRect) -> Self {
        self.tab_list_bounds = Some(bounds);
        self
    }

    /// Sets the active tab-panel content bounds.
    #[must_use]
    pub const fn with_content_bounds(mut self, bounds: A11yRect) -> Self {
        self.content_bounds = Some(bounds);
        self
    }

    /// Sets bounds for the active tab's panes in pane order.
    #[must_use]
    pub fn with_pane_bounds(mut self, bounds: impl IntoIterator<Item = A11yRect>) -> Self {
        self.pane_bounds = bounds.into_iter().collect();
        self
    }
}

/// Builds an accessibility tree from a [`A11ySnapshot`].
#[must_use]
pub fn build(snapshot: &A11ySnapshot) -> AccessibilityTree {
    AccessibilityTree::from_snapshot(snapshot)
}

/// Rooted accessibility tree with deterministic queries and text dump.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessibilityTree {
    root: AccessibilityNode,
}

impl AccessibilityTree {
    /// Wraps an existing root node.
    #[must_use]
    pub fn new(root: AccessibilityNode) -> Self {
        Self { root }
    }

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

        let status = AccessibilityNode::new("status", Role::Status, snapshot.status_text.clone());
        children.push(status);

        let root = AccessibilityNode::new("window", Role::Window, snapshot.window_title.clone())
            .with_optional_bounds(snapshot.window_bounds)
            .with_children(children);
        Self::new(root)
    }

    /// Returns the root node.
    #[must_use]
    pub const fn root(&self) -> &AccessibilityNode {
        &self.root
    }

    /// Consumes the tree and returns its root node.
    #[must_use]
    pub fn into_root(self) -> AccessibilityNode {
        self.root
    }

    /// Finds the first node with the given stable id in pre-order.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&AccessibilityNode> {
        self.root.find_node(id)
    }

    /// Returns the first focused node in pre-order.
    #[must_use]
    pub fn focused(&self) -> Option<&AccessibilityNode> {
        self.root.focused_node()
    }

    /// Number of nodes in the tree, including the root.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.root.count_nodes()
    }

    /// Renders a deterministic indented text dump for debugging and tests.
    ///
    /// Each line is `id role=<role> name=<quoted>` followed, when present, by
    /// `desc=<quoted>` and `bounds=(x,y,width,height)`, then
    /// `focused=<bool> selected=<bool>`. Children are indented by two spaces
    /// per depth level.
    #[must_use]
    pub fn to_text_dump(&self) -> String {
        let mut out = String::new();
        dump_node(&self.root, 0, &mut out);
        out
    }
}

fn dump_node(node: &AccessibilityNode, depth: usize, out: &mut String) {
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

fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panes::Rect;

    fn single_tab_snapshot() -> A11ySnapshot {
        A11ySnapshot::new(
            "Corvnox Terminal",
            vec![A11yTab::new("Tab 1", 1, true)],
            "Ready",
        )
    }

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
}
