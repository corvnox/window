// SPDX-License-Identifier: GPL-3.0-or-later

//! Quake, broadcast, scrollback export, notification center and shell install.

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::workspace::export::{default_export_path, screen_text, write_export};
use crate::workspace::notifications::ConfirmKind;
use crate::workspace::shell_install::install_shell_integration;

impl AppState {
    pub(super) fn ws_toggle_quake(&mut self) {
        if !self.config.quake.enabled {
            self.ws_notify("quick terminal disabled in config");
            return;
        }
        let size = self.window.inner_size();
        self.workspace
            .quake
            .configure(size.width, size.height, &self.config.quake);
        let visible = self.workspace.quake.toggle(true);
        self.ws_notify(if visible {
            "quick terminal shown"
        } else {
            "quick terminal hidden"
        });
        self.dirty = true;
        self.touch_activity();
    }

    pub(super) fn ws_toggle_broadcast(&mut self) {
        let enabled = self.workspace.broadcast.toggle();
        if !self.config.broadcast.enabled {
            self.ws_notify("broadcast disabled in config");
        } else {
            self.ws_notify(if enabled {
                "broadcast input enabled"
            } else {
                "broadcast input disabled"
            });
        }
        self.dirty = true;
    }

    pub(super) fn ws_export_scrollback(&mut self) -> Result<(), WindowError> {
        let config = self.config.export.clone();
        let path = match &config.path {
            Some(path) => std::path::PathBuf::from(path),
            None => match default_export_path() {
                Some(path) => path,
                None => {
                    self.ws_notify("no export path available");
                    return Ok(());
                }
            },
        };
        let text = {
            let screen = self.active_tab().active_session()?.pane().screen();
            screen_text(screen, config.max_bytes)
        };
        match write_export(&path, &text, &config) {
            Ok(bytes) => self.ws_notify(format!("exported {bytes} bytes to {}", path.display())),
            Err(error) => self.ws_notify(format!("export failed: {error}")),
        }
        Ok(())
    }

    pub(super) fn ws_toggle_notification_center(&mut self) {
        if !self.config.notifications.center_enabled {
            return;
        }
        let _ = self.workspace.notifications.toggle();
        self.dirty = true;
    }

    pub(super) fn ws_install_shell(&mut self) {
        if !self.config.shell_integration.enabled {
            self.ws_notify("shell integration install disabled");
            return;
        }
        self.workspace.confirm.open(ConfirmKind::InstallShell);
        self.dirty = true;
    }

    pub(super) fn ws_run_shell_install(&mut self) {
        match install_shell_integration(&self.config.shell_integration) {
            Ok(summary) => self.ws_notify(summary.status_line()),
            Err(error) => self.ws_notify(format!("shell integration failed: {error}")),
        }
    }
}
