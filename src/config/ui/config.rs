// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level UI configuration schema (`[ui]`).

use serde::{Deserialize, Serialize};

use super::{ModuleConfig, RenderingConfig, ScrollbarConfig, TabsConfig, WindowAppearanceConfig};

/// UI chrome dimensions and module/scrollbar preferences (`[ui]`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UiConfig {
    /// Tab strip height; 0 hides the strip visually.
    pub tab_bar_height: u32,
    /// Gap around/between panes.
    pub pane_gap: u32,
    /// Inactive pane border thickness.
    pub pane_border: u32,
    /// Active pane focus border thickness.
    pub focus_border: u32,
    /// Draw the accent focus ring/glow around the active pane (off by default).
    pub focus_ring: bool,
    /// Maximum tab slot width in logical pixels.
    pub tab_width: u32,
    /// Interchangeable UI skin id: a built-in name (`macos-terminal`,
    /// `iterm2`, `kitty`, `powershell`) or a custom `[a-z0-9_-]` name loaded
    /// from the user skins directory.
    pub skin: String,
    /// Optional active-tab indicator override: `none`, `top`, `bottom`/`line`,
    /// or `dot`. `None` inherits the selected skin's `tabs.accent`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab_indicator: Option<String>,
    /// Attachable/detachable module overrides.
    pub modules: ModuleConfig,
    /// Scrollbar presentation and geometry (`[ui.scrollbar]`).
    pub scrollbar: ScrollbarConfig,
    /// Tab strip typography and padding (`[ui.tabs]`).
    pub tabs: TabsConfig,
    /// Window background and transparency appearance (`[ui.window]`).
    pub window: WindowAppearanceConfig,
    /// Terminal glyph rendering toggles (`[ui.rendering]`).
    pub rendering: RenderingConfig,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            tab_bar_height: 36,
            pane_gap: 2,
            pane_border: 0,
            focus_border: 2,
            focus_ring: false,
            tab_width: 180,
            skin: String::from("kitty"),
            tab_indicator: None,
            modules: ModuleConfig::default(),
            scrollbar: ScrollbarConfig::default(),
            tabs: TabsConfig::default(),
            window: WindowAppearanceConfig::default(),
            rendering: RenderingConfig::default(),
        }
    }
}
