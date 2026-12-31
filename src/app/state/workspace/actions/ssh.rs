// SPDX-License-Identifier: GPL-3.0-or-later

//! Optional SSH helper panel actions (list, select, confirmed connect).

use crate::app::state::AppState;
use crate::workspace::notifications::ConfirmKind;
use crate::workspace::ssh_panel::{conn, detect_helper, list_profiles};

impl AppState {
    pub(super) fn ws_ssh_list(&mut self) {
        let config = self.config.ssh_panel.clone();
        match list_profiles(&config) {
            Ok(profiles) => {
                let count = profiles.len();
                let added = self.workspace.ssh.set_profiles(profiles);
                if added {
                    self.ws_notify(format!("loaded {count} ssh profiles"));
                } else {
                    self.ws_notify("no ssh profiles found");
                }
                self.dirty = true;
            }
            Err(error) => self.ws_notify(format!("ssh panel unavailable: {error}")),
        }
    }

    pub(super) fn ws_ssh_next_profile(&mut self) {
        let name = self
            .workspace
            .ssh
            .next_profile()
            .map(|profile| profile.name.clone());
        match name {
            Some(name) => self.ws_notify(format!("ssh profile: {name}")),
            None => self.ws_notify("no ssh profiles loaded"),
        }
        self.dirty = true;
    }

    pub(super) fn ws_ssh_connect(&mut self) {
        let config = self.config.ssh_panel.clone();
        if !self.workspace.ssh.can_connect() {
            self.ws_notify("ssh panel capabilities disabled");
            return;
        }
        let Some(profile) = self.workspace.ssh.selected().map(|p| p.name.clone()) else {
            self.ws_notify("no ssh profile selected");
            return;
        };
        if conn(&config, &profile).is_none() {
            self.ws_notify("ssh connect blocked by policy");
            return;
        }
        let Some(helper) = detect_helper(&config.helper) else {
            self.ws_notify("ssh helper not found");
            return;
        };
        self.workspace.confirm.open(ConfirmKind::SshConnect {
            helper: helper.to_string_lossy().into_owned(),
            profile,
        });
        self.dirty = true;
    }
}
