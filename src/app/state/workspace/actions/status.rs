// SPDX-License-Identifier: GPL-3.0-or-later

//! Status detail composition from workspace runtime state.

use crate::app::state::AppState;

impl AppState {
    /// Whether the notification center overlay is visible.
    pub(crate) fn ws_notifications_visible(&self) -> bool {
        self.workspace.notifications.is_visible()
    }

    /// Closes the notification center overlay.
    pub(crate) fn ws_close_notifications(&mut self) {
        self.workspace.notifications.close();
        self.dirty = true;
    }

    /// Additional status-bar segments for Fase 1 feature state.
    pub(crate) fn ws_status_details(&self) -> Vec<String> {
        let mut details = Vec::new();
        if self.config.notifications.center_enabled && !self.workspace.notifications.is_empty() {
            details.push(format!(
                "notifications {}",
                self.workspace.notifications.len()
            ));
        }
        if self.workspace.broadcast.is_enabled() {
            details.push("broadcast".to_owned());
        }
        if self.workspace.copy_mode.is_active() {
            details.push("copy mode".to_owned());
        }
        if self.workspace.profiles.len() > 1
            && let Some(profile) = self.workspace.active_profile()
        {
            details.push(format!("profile {}", profile.name));
        }
        if self.workspace.quake.is_visible() {
            details.push("quick terminal".to_owned());
        }
        if self.workspace.ssh.is_visible() {
            details.push(format!("ssh {}", self.workspace.ssh.profiles().len()));
        }
        if self.workspace.plugins.enabled() && !self.workspace.plugins.is_empty() {
            details.push(format!("plugins {}", self.workspace.plugins.len()));
        }
        details
    }
}
