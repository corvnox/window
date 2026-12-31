// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared inputs for tab strip painting and hit-testing.

use corvnox_skins::{AccentPosition, TabSpec};

use crate::config::TabsConfig;
use crate::panes::Rect;

/// Inputs shared by tab strip painting and mouse hit-testing.
#[derive(Clone, Debug)]
pub struct TabBarLayoutSpec {
    /// Full tab strip rectangle in window pixels.
    pub bar: Rect,
    /// Number of tabs to lay out.
    pub count: usize,
    /// Index of the active tab.
    pub active: usize,
    /// Maximum logical tab width from `[ui].tab_width`.
    pub max_tab_width: u32,
    /// `[ui.tabs]` configuration (padding and button visibility).
    pub tabs: TabsConfig,
    /// Active skin tab spec.
    pub tab_spec: TabSpec,
    /// `[ui].tab_indicator` override.
    pub indicator_override: Option<AccentPosition>,
    /// DPI scale factor.
    pub scale: f32,
    /// Height of the tab font in physical pixels.
    pub font_height: u32,
}
