// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility controls and notification summaries derived from workspace state.

use crate::app::state::AppState;

impl AppState {
    pub(super) fn ws_a11y_controls(&self) -> Vec<String> {
        if !self.config.a11y.enabled {
            return Vec::new();
        }
        let mut controls = vec![
            format!("Copy mode: {}", self.workspace.copy_mode.is_active()),
            format!("Broadcast: {}", self.workspace.broadcast.is_enabled()),
            format!(
                "Quick terminal: {}",
                if self.workspace.quake.is_visible() {
                    "visible"
                } else {
                    "hidden"
                }
            ),
            format!("Notifications: {}", self.workspace.notifications.len()),
            format!("Quick terminal enabled: {}", self.config.quake.enabled),
        ];
        if let Some(profile) = self.workspace.active_profile() {
            controls.push(format!("Profile: {}", profile.name));
        }
        if self.workspace.ssh.is_visible() {
            controls.push(format!(
                "SSH panel: {} profiles",
                self.workspace.ssh.profiles().len()
            ));
        }
        if self.workspace.plugins.enabled() && !self.workspace.plugins.is_empty() {
            controls.push(format!("Plugin surfaces: {}", self.workspace.plugins.len()));
        }
        controls.truncate(self.config.a11y.max_nodes);
        controls
    }

    pub(super) fn ws_notifications_summary(&self) -> Option<String> {
        if !self.config.notifications.center_enabled || self.workspace.notifications.is_empty() {
            return None;
        }
        Some(format!(
            "{} notifications",
            self.workspace.notifications.len()
        ))
    }
}
