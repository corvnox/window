// SPDX-License-Identifier: GPL-3.0-or-later

//! Draft value formatting for settings rows.

use crate::config::ModuleId;

use super::bounds::opacity_percent;
use super::field::SettingsField;
use super::state::SettingsState;

impl SettingsState {
    /// Display value of `field` from the current draft.
    #[must_use]
    pub fn value_of(&self, field: SettingsField) -> String {
        match field {
            SettingsField::CellWidth => self.draft.cell_width.to_string(),
            SettingsField::CellHeight => self.draft.cell_height.to_string(),
            SettingsField::Padding => self.draft.padding.to_string(),
            SettingsField::FontSize => self.draft.font.size.to_string(),
            SettingsField::UseSystemFont => self.draft.system_font_enabled().to_string(),
            SettingsField::OpacityPercent => {
                format!("{}%", opacity_percent(self.draft.opacity))
            }
            SettingsField::TitlebarMode => self.draft.titlebar_mode.as_str().to_owned(),
            SettingsField::ThemePreset => self.draft.theme.preset.as_str().to_owned(),
            SettingsField::InterfaceSkin => self.draft.ui.skin.clone(),
            SettingsField::TitlebarModule => {
                self.draft.ui.module_enabled(ModuleId::Titlebar).to_string()
            }
            SettingsField::TabBarModule => {
                self.draft.ui.module_enabled(ModuleId::TabBar).to_string()
            }
            SettingsField::MenuBarModule => {
                self.draft.ui.module_enabled(ModuleId::MenuBar).to_string()
            }
            SettingsField::StatusBarModule => self
                .draft
                .ui
                .module_enabled(ModuleId::StatusBar)
                .to_string(),
            SettingsField::SidebarModule => {
                self.draft.ui.module_enabled(ModuleId::Sidebar).to_string()
            }
            SettingsField::InitialCols => self.draft.initial_cols.to_string(),
            SettingsField::InitialRows => self.draft.initial_rows.to_string(),
            SettingsField::ScrollbackLines => self.draft.scrollback_lines.to_string(),
            SettingsField::TabBarHeight => self.draft.ui.tab_bar_height.to_string(),
            SettingsField::PaneGap => self.draft.ui.pane_gap.to_string(),
            SettingsField::PaneBorder => self.draft.ui.pane_border.to_string(),
            SettingsField::FocusBorder => self.draft.ui.focus_border.to_string(),
            SettingsField::TabWidth => self.draft.ui.tab_width.to_string(),
            SettingsField::ScrollbarMode => self.draft.ui.scrollbar.mode.as_str().to_owned(),
            SettingsField::ScrollbarLineWidth => self.draft.ui.scrollbar.line_width.to_string(),
            SettingsField::ScrollbarBarWidth => self.draft.ui.scrollbar.bar_width.to_string(),
            SettingsField::ScrollbarMargin => self.draft.ui.scrollbar.margin.to_string(),
            SettingsField::ScrollbarMinThumb => self.draft.ui.scrollbar.min_thumb.to_string(),
            SettingsField::TabFontSize => self.draft.ui.tabs.font_size.to_string(),
            SettingsField::TabPaddingX => self.draft.ui.tabs.padding_x.to_string(),
            SettingsField::TabPaddingY => self.draft.ui.tabs.padding_y.to_string(),
            SettingsField::BlocksEnabled => self.draft.blocks.enabled.to_string(),
            SettingsField::LinksEnabled => self.draft.links.enabled.to_string(),
            SettingsField::NotificationsEnabled => self.draft.notifications.enabled.to_string(),
            SettingsField::RestoreEnabled => self.draft.restore.enabled.to_string(),
            SettingsField::QuakeEnabled => self.draft.quake.enabled.to_string(),
            SettingsField::BroadcastEnabled => self.draft.broadcast.enabled.to_string(),
            SettingsField::CopyModeEnabled => self.draft.copy_mode.enabled.to_string(),
            SettingsField::ProfilesEnabled => self.draft.profiles.enabled.to_string(),
            SettingsField::A11yEnabled => self.draft.a11y.enabled.to_string(),
            SettingsField::GalleryLivePreview => self.draft.gallery.live_preview.to_string(),
            SettingsField::SshEnabled => self.draft.ssh_panel.enabled.to_string(),
            SettingsField::PluginsEnabled => self.draft.plugins.enabled.to_string(),
            SettingsField::ShortcutsEnabled => self.draft.shortcuts.enabled.to_string(),
            SettingsField::ShellIntegrationEnabled => {
                self.draft.shell_integration.enabled.to_string()
            }
            SettingsField::PanesPerPaneZoom => self.draft.panes.per_pane_zoom.to_string(),
            SettingsField::ExportEnabled => self.draft.export.enabled.to_string(),
            SettingsField::TabPinBlocksClose => self.draft.tabs.pin_blocks_close.to_string(),
            SettingsField::CursorBlink => self.draft.cursor.blink.to_string(),
            SettingsField::MotionReduced => self.draft.motion.reduced.to_string(),
        }
    }

    /// Display value of the selected field.
    #[must_use]
    pub fn value_label(&self) -> String {
        self.value_of(self.current_field())
    }
}
