// SPDX-License-Identifier: GPL-3.0-or-later

//! Inline tab rename and quick selector keyboard handlers.

use winit::keyboard::{Key, NamedKey};

use crate::app::state::AppState;

impl AppState {
    pub(crate) fn handle_rename_key(&mut self, key: &Key, text: Option<&str>) -> bool {
        if !self.workspace.rename.is_active() {
            return false;
        }
        match key {
            Key::Named(NamedKey::Escape) => self.workspace.rename.cancel(),
            Key::Named(NamedKey::Enter) => {
                if let Some(title) = self.workspace.rename.commit() {
                    let tab = self.active_tab_mut();
                    tab.title = title.clone();
                    tab.manual_title = Some(title);
                    tab.title_from_event = true;
                    self.refresh_title();
                }
            }
            Key::Named(NamedKey::Backspace) => {
                self.workspace.rename.backspace();
            }
            Key::Named(NamedKey::Space) => {
                self.workspace.rename.insert(' ');
            }
            Key::Character(value) => {
                if let Some(ch) = value.chars().next() {
                    self.workspace.rename.insert(ch);
                }
            }
            _ => {
                if let Some(ch) = text.and_then(|value| value.chars().next()) {
                    self.workspace.rename.insert(ch);
                }
            }
        }
        self.dirty = true;
        true
    }

    pub(crate) fn handle_quick_selector_key(&mut self, key: &Key) -> bool {
        if !self.workspace.quick_tabs.is_open() {
            return false;
        }
        let count = self.tabs.len();
        match key {
            Key::Named(NamedKey::Escape) => self.workspace.quick_tabs.close(),
            Key::Named(NamedKey::ArrowDown | NamedKey::Tab) => {
                self.workspace.quick_tabs.step(count, true);
            }
            Key::Named(NamedKey::ArrowUp) => {
                self.workspace.quick_tabs.step(count, false);
            }
            Key::Named(NamedKey::Enter) => {
                if let Some(index) = (count > 0).then(|| self.workspace.quick_tabs.selected(count))
                {
                    self.active = index.min(count - 1);
                    self.clear_active_attention();
                    self.refresh_title();
                }
                self.workspace.quick_tabs.close();
            }
            _ => return true,
        }
        self.dirty = true;
        true
    }
}
