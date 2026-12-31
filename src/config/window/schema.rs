// SPDX-License-Identifier: GPL-3.0-or-later

//! Deserialized window configuration fields.

use serde::{Deserialize, Serialize};

use crate::config::features::{
    A11yConfig, BlocksConfig, BroadcastConfig, CopyModeConfig, CursorConfig, ExportConfig,
    GalleryConfig, LinksConfig, MotionConfig, NotificationsConfig, PanesConfig, PluginsConfig,
    ProfilesConfig, QuakeConfig, RestoreConfig, SearchConfig, ShellIntegrationConfig,
    ShortcutsConfig, SshPanelConfig, TabBehaviorConfig,
};
use crate::config::{
    ClipboardConfig, EffectsConfig, FontConfig, ThemeConfig, TitlebarMode, UiConfig,
};

/// Window-local configuration applied by the desktop host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WindowConfig {
    /// Fallback cell width in logical pixels (used without a system font).
    pub cell_width: u32,
    /// Fallback cell height in logical pixels (used without a system font).
    pub cell_height: u32,
    /// Terminal surface padding in logical pixels (all sides).
    pub padding: u32,
    /// Initial terminal columns.
    pub initial_cols: u32,
    /// Initial terminal rows.
    pub initial_rows: u32,
    /// Window title (non-empty, no control characters).
    pub title: String,
    /// Scrollback lines requested for sessions.
    pub scrollback_lines: usize,
    /// Chrome dimensions.
    pub ui: UiConfig,
    /// Theme preset selection and resolved color tokens.
    pub theme: ThemeConfig,
    /// System font options.
    pub font: FontConfig,
    /// Clipboard protocol policy (`[clipboard]`); OSC 52 write/read are denied
    /// by default.
    pub clipboard: ClipboardConfig,
    /// Post-processing effects configuration (`[effects]`).
    pub effects: EffectsConfig,
    /// Deprecated top-level alias for `[font].use_system`; when present it
    /// overrides the `[font]` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_system_font: Option<bool>,
    /// Window decoration strategy.
    pub titlebar_mode: TitlebarMode,
    /// Window opacity in `0.2..=1.0`; values below 1.0 request a transparent
    /// window and are applied through the surface alpha mode when supported.
    pub opacity: f32,
    #[doc = "Command block history configuration (`[blocks]`)."]
    pub blocks: BlocksConfig,
    #[doc = "Shell integration installer configuration (`[shell_integration]`)."]
    pub shell_integration: ShellIntegrationConfig,
    #[doc = "History search defaults (`[search]`)."]
    pub search: SearchConfig,
    #[doc = "Keyboard copy-mode configuration (`[copy_mode]`)."]
    pub copy_mode: CopyModeConfig,
    #[doc = "Hyperlink policy configuration (`[links]`)."]
    pub links: LinksConfig,
    #[doc = "Notification center configuration (`[notifications]`)."]
    pub notifications: NotificationsConfig,
    #[doc = "Session/window restore configuration (`[restore]`)."]
    pub restore: RestoreConfig,
    #[doc = "Pane layout and zoom configuration (`[panes]`)."]
    pub panes: PanesConfig,
    #[doc = "Tab behavior configuration (`[tabs]`)."]
    pub tabs: TabBehaviorConfig,
    #[doc = "Terminal profiles configuration (`[profiles]`)."]
    pub profiles: ProfilesConfig,
    #[doc = "Accessibility/AT-SPI bridge configuration (`[a11y]`)."]
    pub a11y: A11yConfig,
    #[doc = "Reduced-motion policy (`[motion]`)."]
    pub motion: MotionConfig,
    #[doc = "Cursor shape configuration (`[cursor]`)."]
    pub cursor: CursorConfig,
    #[doc = "Quick terminal / dropdown configuration (`[quake]`)."]
    pub quake: QuakeConfig,
    #[doc = "Input broadcast configuration (`[broadcast]`)."]
    pub broadcast: BroadcastConfig,
    #[doc = "Scrollback export configuration (`[export]`)."]
    pub export: ExportConfig,
    #[doc = "Optional SSH panel helper configuration (`[ssh_panel]`)."]
    pub ssh_panel: SshPanelConfig,
    #[doc = "Declarative plugin surface configuration (`[plugins]`)."]
    pub plugins: PluginsConfig,
    #[doc = "Configurable shortcut overrides (`[shortcuts]`)."]
    pub shortcuts: ShortcutsConfig,
    #[doc = "Theme/skin gallery configuration (`[gallery]`)."]
    pub gallery: GalleryConfig,
}
