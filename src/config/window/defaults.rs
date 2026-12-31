// SPDX-License-Identifier: GPL-3.0-or-later

//! Default values for [`WindowConfig`].

use super::schema::WindowConfig;
use crate::config::{
    ClipboardConfig, EffectsConfig, FontConfig, ThemeConfig, TitlebarMode, UiConfig,
    features::{
        A11yConfig, BlocksConfig, BroadcastConfig, CopyModeConfig, CursorConfig, ExportConfig,
        GalleryConfig, LinksConfig, MotionConfig, NotificationsConfig, PanesConfig, PluginsConfig,
        ProfilesConfig, QuakeConfig, RestoreConfig, SearchConfig, ShellIntegrationConfig,
        ShortcutsConfig, SshPanelConfig, TabBehaviorConfig,
    },
};

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            cell_width: 8,
            cell_height: 16,
            padding: 10,
            initial_cols: 120,
            initial_rows: 36,
            title: "Corvnox Terminal".to_owned(),
            scrollback_lines: 10_000,
            ui: UiConfig::default(),
            theme: ThemeConfig::default(),
            font: FontConfig::default(),
            clipboard: ClipboardConfig::default(),
            effects: EffectsConfig::default(),
            use_system_font: None,
            titlebar_mode: TitlebarMode::Native,
            opacity: 1.0,
            blocks: BlocksConfig::default(),
            shell_integration: ShellIntegrationConfig::default(),
            search: SearchConfig::default(),
            copy_mode: CopyModeConfig::default(),
            links: LinksConfig::default(),
            notifications: NotificationsConfig::default(),
            restore: RestoreConfig::default(),
            panes: PanesConfig::default(),
            tabs: TabBehaviorConfig::default(),
            profiles: ProfilesConfig::default(),
            a11y: A11yConfig::default(),
            motion: MotionConfig::default(),
            cursor: CursorConfig::default(),
            quake: QuakeConfig::default(),
            broadcast: BroadcastConfig::default(),
            export: ExportConfig::default(),
            ssh_panel: SshPanelConfig::default(),
            plugins: PluginsConfig::default(),
            shortcuts: ShortcutsConfig::default(),
            gallery: GalleryConfig::default(),
        }
    }
}
