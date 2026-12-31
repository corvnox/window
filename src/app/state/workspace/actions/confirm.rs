// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirmed action execution for links, dropped files, shell install and SSH.

use std::process::{Command, Stdio};

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::workspace::notifications::ConfirmKind;

impl AppState {
    pub(super) fn ws_execute_confirm(&mut self, kind: ConfirmKind) -> Result<(), WindowError> {
        match kind {
            ConfirmKind::OpenLink(uri) => self.ws_open_link(&uri),
            ConfirmKind::CopyLink(uri) => self.ws_copy_text(&uri, "link"),
            ConfirmKind::DroppedFiles(text) => {
                self.send_paste_text(&text)?;
                self.ws_notify("pasted dropped file paths");
            }
            ConfirmKind::SshConnect { helper, profile } => {
                self.ws_ssh_open_tab(&helper, &profile)?;
            }
            ConfirmKind::InstallShell => self.ws_run_shell_install(),
        }
        self.dirty = true;
        Ok(())
    }

    fn ws_open_link(&mut self, uri: &str) {
        if self.workspace.link_policy.accept(uri).is_none() {
            self.ws_notify("hyperlink blocked by link policy");
            return;
        }
        let result = Command::new("xdg-open")
            .arg(uri)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        match result {
            Ok(_) => self.ws_notify("opened link"),
            Err(error) => self.ws_notify(format!("could not open link: {error}")),
        }
    }
}
