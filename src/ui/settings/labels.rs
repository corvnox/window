// SPDX-License-Identifier: GPL-3.0-or-later

//! Short English settings row labels.

use super::field::SettingsField;

impl SettingsField {
    /// Short English row label shown in the settings modal.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::CellWidth => "Cell width (fallback)",
            Self::CellHeight => "Cell height (fallback)",
            Self::Padding => "Padding",
            Self::FontSize => "Font size",
            Self::UseSystemFont => "Use system font",
            Self::OpacityPercent => "Opacity",
            Self::TitlebarMode => "Titlebar mode",
            Self::ThemePreset => "Theme preset",
            Self::InterfaceSkin => "Interface skin",
            Self::TitlebarModule => "Titlebar module",
            Self::TabBarModule => "Tab bar module",
            Self::MenuBarModule => "Menu bar module",
            Self::StatusBarModule => "Status bar module",
            Self::SidebarModule => "Sidebar module",
            Self::InitialCols => "Initial columns",
            Self::InitialRows => "Initial rows",
            Self::ScrollbackLines => "Scrollback lines",
            Self::TabBarHeight => "Tab bar height",
            Self::PaneGap => "Pane gap",
            Self::PaneBorder => "Pane border",
            Self::FocusBorder => "Focus border",
            Self::TabWidth => "Tab width",
            Self::ScrollbarMode => "Scrollbar mode",
            Self::ScrollbarLineWidth => "Scrollbar line width",
            Self::ScrollbarBarWidth => "Scrollbar bar width",
            Self::ScrollbarMargin => "Scrollbar margin",
            Self::ScrollbarMinThumb => "Scrollbar min thumb",
            Self::TabFontSize => "Tab font size",
            Self::TabPaddingX => "Tab padding X",
            Self::TabPaddingY => "Tab padding Y",
            Self::BlocksEnabled => "Command blocks enabled",
            Self::LinksEnabled => "Link actions enabled",
            Self::NotificationsEnabled => "Notification center enabled",
            Self::RestoreEnabled => "Session restore enabled",
            Self::QuakeEnabled => "Quick terminal enabled",
            Self::BroadcastEnabled => "Input broadcast enabled",
            Self::CopyModeEnabled => "Copy mode enabled",
            Self::ProfilesEnabled => "Terminal profiles enabled",
            Self::A11yEnabled => "Accessibility enabled",
            Self::GalleryLivePreview => "Gallery live preview",
            Self::SshEnabled => "SSH panel enabled",
            Self::PluginsEnabled => "Plugin surfaces enabled",
            Self::ShortcutsEnabled => "Configurable shortcuts enabled",
            Self::ShellIntegrationEnabled => "Shell integration enabled",
            Self::PanesPerPaneZoom => "Per-pane zoom",
            Self::ExportEnabled => "Scrollback export enabled",
            Self::TabPinBlocksClose => "Pinned tabs block close",
            Self::CursorBlink => "Cursor blink",
            Self::MotionReduced => "Reduced motion",
        }
    }
}
