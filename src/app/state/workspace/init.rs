// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace state construction from configuration and registry skins.

use crate::config::WindowConfig;
use crate::workspace::broadcast::BroadcastInput;
use crate::workspace::copy_mode::CopyMode;
use crate::workspace::gallery::Gallery;
use crate::workspace::layout::LayoutStore;
use crate::workspace::links::{LinkHover, LinkPolicy};
use crate::workspace::notifications::NotificationCenter;
use crate::workspace::plugins::PluginRegistry;
use crate::workspace::profiles::load_profiles;
use crate::workspace::quake::QuakeState;
use crate::workspace::shortcuts::ShortcutMap;
use crate::workspace::ssh_panel::SshPanel;
use crate::workspace::tabs::{QuickSelector, RenameInput};

use super::model::WorkspaceState;

impl WorkspaceState {
    /// Builds runtime feature state from config at startup.
    pub(crate) fn new(config: &WindowConfig, width: u32, height: u32, skins: &[String]) -> Self {
        let mut quake = QuakeState::default();
        quake.configure(width, height, &config.quake);
        Self {
            blocks: std::collections::HashMap::new(),
            rename: RenameInput::new(config.tabs.max_title_chars),
            quick_tabs: QuickSelector::new(config.tabs.quick_selector_max),
            saved_layouts: LayoutStore::new(config.panes.max_saved_layouts),
            link_policy: LinkPolicy::from_config(&config.links),
            link_hover: LinkHover::default(),
            confirm: crate::workspace::notifications::ConfirmState::default(),
            notifications: NotificationCenter::new(
                config.notifications.max_items,
                config.notifications.quiet_bells,
                config.notifications.enabled,
            ),
            copy_mode: CopyMode::default(),
            profiles: load_profiles(&config.profiles),
            profile_index: 0,
            quake,
            broadcast: BroadcastInput::from_config(&config.broadcast),
            gallery: Gallery::build(&config.gallery, skins),
            shortcuts: ShortcutMap::from_config(&config.shortcuts),
            ssh: SshPanel::initialize(&config.ssh_panel),
            plugins: PluginRegistry::from_config(&config.plugins),
            ime_status: None,
            dropped_paths: Vec::new(),
            divider_drag: None,
            export_config: config.export.clone(),
        }
    }
}
