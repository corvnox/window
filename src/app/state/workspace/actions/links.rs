// SPDX-License-Identifier: GPL-3.0-or-later

//! Link hover, confirmed link actions and dropped-file confirmations.

use winit::keyboard::{Key, NamedKey};

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::workspace::notifications::ConfirmKind;

impl AppState {
    pub(crate) fn ws_update_link_hover(&mut self, inside_active_pane: bool) {
        let raw = if inside_active_pane {
            self.active_hyperlink().map(str::to_owned)
        } else {
            None
        };
        let accepted = raw.and_then(|uri| self.workspace.link_policy.accept(&uri));
        self.workspace.link_hover.set(accepted);
    }

    pub(super) fn ws_link_action(&mut self, open: bool) -> Result<(), WindowError> {
        let Some(raw) = self.active_hyperlink().map(str::to_owned) else {
            self.ws_notify("no hyperlink under the pointer");
            return Ok(());
        };
        let Some(uri) = self.workspace.link_policy.accept(&raw) else {
            self.ws_notify("hyperlink blocked by link policy");
            return Ok(());
        };
        let kind = if open {
            ConfirmKind::OpenLink(uri)
        } else {
            ConfirmKind::CopyLink(uri)
        };
        if self.workspace.link_policy.requires_confirmation() {
            self.workspace.confirm.open(kind);
            self.dirty = true;
        } else {
            self.ws_execute_confirm(kind)?;
        }
        Ok(())
    }

    pub(crate) fn ws_handle_confirm_key(&mut self, key: &Key) -> Result<bool, WindowError> {
        if !self.workspace.confirm.is_open() {
            return Ok(false);
        }
        let answer = match key {
            Key::Named(NamedKey::Enter) => Some(true),
            Key::Named(NamedKey::Escape) => Some(false),
            Key::Character(value) if value.eq_ignore_ascii_case("y") => Some(true),
            Key::Character(value) if value.eq_ignore_ascii_case("n") => Some(false),
            _ => None,
        };
        let outcome = self.workspace.confirm.handle_key(answer);
        self.dirty = true;
        if let crate::workspace::notifications::ConfirmOutcome::Confirmed(kind) = outcome {
            self.workspace.dropped_paths.clear();
            self.ws_execute_confirm(kind)?;
        } else if matches!(
            outcome,
            crate::workspace::notifications::ConfirmOutcome::Cancelled
        ) {
            self.workspace.dropped_paths.clear();
        }
        Ok(true)
    }

    pub(crate) fn ws_handle_dropped_file(&mut self, path: &std::path::Path) {
        let text = path.to_string_lossy();
        let clean: String = text
            .chars()
            .filter(|ch| !ch.is_control())
            .take(1024)
            .collect();
        if clean.trim().is_empty() {
            return;
        }
        if self.workspace.dropped_paths.len() >= crate::workspace::notifications::MAX_DROPPED_FILES
        {
            self.ws_notify("too many dropped files");
            return;
        }
        self.workspace.dropped_paths.push(clean);
        if !self
            .workspace
            .confirm
            .open_dropped(&self.workspace.dropped_paths)
        {
            self.ws_notify("dropped path was empty");
            return;
        }
        self.dirty = true;
        self.touch_activity();
    }
}
