// SPDX-License-Identifier: GPL-3.0-or-later

//! Serializable restore metadata schema.

use serde::{Deserialize, Serialize};

use crate::workspace::layout::PaneShape;

/// Current restore file schema version.
pub const RESTORE_VERSION: u32 = 1;

/// Restored window metadata.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RestoreState {
    /// Schema version.
    pub version: u32,
    /// Tabs in strip order.
    pub tabs: Vec<TabSnapshot>,
    /// Active tab index.
    pub active_tab: usize,
}

impl Default for RestoreState {
    fn default() -> Self {
        Self {
            version: RESTORE_VERSION,
            tabs: Vec::new(),
            active_tab: 0,
        }
    }
}

/// Restored tab metadata.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TabSnapshot {
    /// Tab title.
    pub title: String,
    /// Manual title override, when set.
    pub manual_title: Option<String>,
    /// Whether the tab is pinned.
    pub pinned: bool,
    /// Pane split shape.
    pub layout: Option<PaneShape>,
    /// Per-pane metadata in in-order leaf order.
    pub panes: Vec<PaneSnapshot>,
}

impl Default for TabSnapshot {
    fn default() -> Self {
        Self {
            title: "Tab".to_owned(),
            manual_title: None,
            pinned: false,
            layout: Some(PaneShape::Leaf(0)),
            panes: vec![PaneSnapshot::default()],
        }
    }
}

/// Restored per-pane metadata (cwd/title only).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PaneSnapshot {
    /// Last sanitized working directory.
    pub cwd: Option<String>,
}
