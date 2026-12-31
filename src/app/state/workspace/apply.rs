// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace feature state updates on live config reload and resize.

use crate::config::WindowConfig;

use super::model::WorkspaceState;

impl WorkspaceState {
    /// Reapplies config-derived workspace state while keeping transient UI
    /// state (open confirmation, dropped paths, IME buffer, block histories).
    pub(crate) fn apply_config(
        &mut self,
        config: &WindowConfig,
        width: u32,
        height: u32,
        skins: &[String],
    ) {
        self.link_policy = crate::workspace::links::LinkPolicy::from_config(&config.links);
        if !config.links.enabled {
            self.link_hover.clear();
        }
        self.notifications = crate::workspace::notifications::NotificationCenter::new(
            config.notifications.max_items,
            config.notifications.quiet_bells,
            config.notifications.enabled,
        );
        self.profiles = crate::workspace::profiles::load_profiles(&config.profiles);
        self.profile_index = self
            .profile_index
            .min(self.profiles.len().saturating_sub(1));
        self.quake.configure(width, height, &config.quake);
        self.broadcast =
            crate::workspace::broadcast::BroadcastInput::from_config(&config.broadcast);
        self.gallery = crate::workspace::gallery::Gallery::build(&config.gallery, skins);
        self.shortcuts = crate::workspace::shortcuts::ShortcutMap::from_config(&config.shortcuts);
        self.ssh = crate::workspace::ssh_panel::SshPanel::initialize(&config.ssh_panel);
        self.plugins = crate::workspace::plugins::PluginRegistry::from_config(&config.plugins);
        self.export_config = config.export.clone();
        self.rename = crate::workspace::tabs::RenameInput::new(config.tabs.max_title_chars);
        self.quick_tabs =
            crate::workspace::tabs::QuickSelector::new(config.tabs.quick_selector_max);
        if !config.copy_mode.enabled {
            self.copy_mode.exit();
        }
        if !config.quake.enabled && self.quake.is_visible() {
            self.quake.configure(width, height, &config.quake);
        }
    }

    /// Updates quake geometry on window resize.
    pub(crate) fn on_resize(&mut self, width: u32, height: u32, config: &WindowConfig) {
        self.quake.configure(width, height, &config.quake);
    }

    /// Whether any workspace modal captures keyboard input.
    pub(crate) fn modal_open(&self) -> bool {
        self.confirm.is_open()
            || self.rename.is_active()
            || self.quick_tabs.is_open()
            || self.notifications.is_visible()
    }
}
