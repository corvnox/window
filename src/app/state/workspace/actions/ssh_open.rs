// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH helper connect tab spawn with capability re-check.

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::session_bridge::SessionBridge;
use crate::workspace::ssh_panel::{conn, detect_helper};

impl AppState {
    pub(super) fn ws_ssh_open_tab(
        &mut self,
        helper: &str,
        profile: &str,
    ) -> Result<(), WindowError> {
        let config = self.config.ssh_panel.clone();
        let Some(args) = conn(&config, profile) else {
            self.ws_notify("ssh connect blocked by policy");
            return Ok(());
        };
        let Some(detected) = detect_helper(&config.helper) else {
            self.ws_notify("ssh helper not found");
            return Ok(());
        };
        let helper_text = detected.to_string_lossy();
        if helper_text != helper && helper != config.helper {
            self.ws_notify("ssh helper changed; cancelled");
            return Ok(());
        }
        let (cols, rows) = self.active_tab().active_session()?.size();
        let scrollback = self.scrollback_lines;
        let colors = self.config.theme.terminal_colors();
        let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let session = SessionBridge::spawn_command_with_colors(
            cols,
            rows,
            scrollback,
            &helper_text,
            &arg_refs,
            colors,
        )?;
        self.ws_push_new_tab(session, format!("ssh {profile}"));
        self.ws_notify(format!("connecting ssh profile {profile}"));
        Ok(())
    }
}
