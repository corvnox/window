// SPDX-License-Identifier: GPL-3.0-or-later

//! Boolean and enum row toggles.

use crate::config::ModuleId;

use super::field::SettingsField;
use super::state::SettingsState;

impl SettingsState {
    /// Toggles a boolean enum row; returns whether it changed.
    pub fn toggle(&mut self) -> bool {
        if self.toggle_feature() {
            return true;
        }
        match self.current_field() {
            SettingsField::UseSystemFont => {
                let next = !self.draft.system_font_enabled();
                self.draft.set_system_font(next);
                true
            }
            SettingsField::TitlebarMode => {
                self.draft.titlebar_mode = self.draft.titlebar_mode.next();
                true
            }
            SettingsField::ThemePreset => {
                let next = self.draft.theme.preset.next();
                self.draft.theme.apply_preset(next);
                true
            }
            SettingsField::InterfaceSkin => {
                self.cycle_skin(1);
                true
            }
            SettingsField::TitlebarModule => {
                self.draft.ui.toggle_module(ModuleId::Titlebar);
                true
            }
            SettingsField::TabBarModule => {
                self.draft.ui.toggle_module(ModuleId::TabBar);
                true
            }
            SettingsField::MenuBarModule => {
                self.draft.ui.toggle_module(ModuleId::MenuBar);
                true
            }
            SettingsField::StatusBarModule => {
                self.draft.ui.toggle_module(ModuleId::StatusBar);
                true
            }
            SettingsField::SidebarModule => {
                self.draft.ui.toggle_module(ModuleId::Sidebar);
                true
            }
            SettingsField::ScrollbarMode => {
                self.draft.ui.scrollbar.mode = self.draft.ui.scrollbar.mode.next();
                true
            }
            _ => false,
        }
    }
}
