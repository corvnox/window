// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared workspace action helpers: status notifications and clipboard copy.

use winit::keyboard::{Key, ModifiersState};

use crate::app::state::AppState;
use crate::input::Action;
use crate::workspace::notifications::NotificationKind;

impl AppState {
    pub(crate) fn ws_notify(&mut self, text: impl AsRef<str>) {
        let tab_id = self.active_tab().id;
        if self
            .workspace
            .notifications
            .push(NotificationKind::Status, tab_id, text.as_ref())
        {
            self.dirty = true;
        }
    }

    pub(super) fn ws_copy_text(&mut self, text: &str, label: &str) {
        match self.clipboard.copy_text(text) {
            Ok(()) => self.ws_notify(format!("copied {label}")),
            Err(error) => self.ws_notify(format!("copy failed: {error}")),
        }
    }
}

impl AppState {
    pub(super) fn ws_push_new_tab(
        &mut self,
        session: crate::session_bridge::SessionBridge,
        title: String,
    ) -> u64 {
        let tab_id = self.next_tab_id;
        self.next_tab_id = self.next_tab_id.saturating_add(1);
        self.tabs
            .push(crate::app::state::Tab::new(tab_id, session, title));
        self.active = self.tabs.len() - 1;
        self.workspace.ensure_block_history(
            tab_id,
            crate::panes::PaneId::new(1),
            self.config.blocks.max_blocks,
        );
        self.touch_activity();
        self.refresh_title();
        self.dirty = true;
        tab_id
    }
}

impl AppState {
    /// Resolves configured shortcut overrides before built-in bindings.
    pub(crate) fn ws_resolve_shortcut(&self, key: &Key, mods: ModifiersState) -> Option<Action> {
        self.workspace.shortcuts.resolve(key, mods)
    }

    /// Stores sanitized IME preedit/commit status for accessibility.
    pub(crate) fn ws_set_ime_status(&mut self, status: Option<String>) {
        let clean = status.map(|text| {
            text.chars()
                .filter(|ch| !ch.is_control())
                .take(128)
                .collect::<String>()
        });
        if self.workspace.ime_status != clean {
            self.workspace.ime_status = clean;
            self.dirty = true;
        }
    }

    /// Whether a workspace modal (confirm/rename/quick selector) is open.
    pub(crate) fn ws_confirm_open(&self) -> bool {
        self.workspace.confirm.is_open()
    }
}
