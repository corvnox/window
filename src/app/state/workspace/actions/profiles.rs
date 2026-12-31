// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal profile cycling and profile-based tab creation.

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::session_bridge::SessionBridge;
use crate::workspace::profiles::Profiles;

impl AppState {
    pub(super) fn ws_cycle_profile(&mut self) {
        let count = self.workspace.profiles.len();
        if count == 0 {
            self.ws_notify("no terminal profiles configured");
            return;
        }
        self.workspace.profile_index = Profiles::cycle(self.workspace.profile_index, count);
        if let Some(profile) = self.workspace.active_profile() {
            let name = profile.name.clone();
            self.ws_notify(format!("profile: {name}"));
        }
        self.dirty = true;
    }

    pub(super) fn ws_new_tab_with_profile(&mut self) -> Result<(), WindowError> {
        let Some(profile) = self.workspace.active_profile().cloned() else {
            self.ws_notify("no terminal profiles configured");
            return Ok(());
        };
        let (cols, rows) = self.active_tab().active_session()?.size();
        let scrollback = self.scrollback_lines;
        let colors = self.config.theme.terminal_colors();
        let shell = if profile.shell.trim().is_empty() {
            std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_owned())
        } else {
            profile.shell.clone()
        };
        let env = profile.env_values();
        let session = SessionBridge::spawn_configured(
            cols,
            rows,
            scrollback,
            colors,
            &shell,
            &[],
            profile.cwd.as_deref(),
            &env,
        )?;
        let name = profile.name.clone();
        self.ws_push_new_tab(session, name.clone());
        self.ws_notify(format!("opened profile {name}"));
        Ok(())
    }
}
