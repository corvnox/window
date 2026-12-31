// SPDX-License-Identifier: GPL-3.0-or-later

//! Host-level action dispatch from shortcuts and the command palette.

use winit::window::Fullscreen;

use crate::app::state::AppState;
use crate::config::ModuleId;
use crate::error::WindowError;
use crate::input::Action;
use crate::panes::Axis;

impl AppState {
    /// Applies a host-level action from a shortcut or the command palette.
    pub fn apply_action(&mut self, action: Action) -> Result<(), WindowError> {
        self.menu_open = None;
        self.cancel_context_menu();
        self.cancel_scrollbar_drag();
        if action != Action::FindHistory {
            self.close_search();
        }
        match action {
            Action::FindHistory => self.toggle_search(),
            Action::Quit => self.should_exit = true,
            Action::NewTab => self.new_tab()?,
            Action::CloseTab => self.close_tab()?,
            Action::NextTab => {
                self.active = (self.active + 1) % self.tabs.len();
                self.clear_active_attention();
                self.refresh_title();
                self.dirty = true;
            }
            Action::PreviousTab => {
                self.active = (self.active + self.tabs.len() - 1) % self.tabs.len();
                self.clear_active_attention();
                self.refresh_title();
                self.dirty = true;
            }
            Action::CopyScreen => self.copy_screen()?,
            Action::PasteClipboard => self.paste_clipboard()?,
            Action::ToggleFullscreen => {
                self.fullscreen = !self.fullscreen;
                self.window.set_fullscreen(if self.fullscreen {
                    Some(Fullscreen::Borderless(None))
                } else {
                    None
                });
            }
            Action::ZoomIn => self.set_zoom(self.zoom.saturating_add(1))?,
            Action::ZoomOut => self.set_zoom(self.zoom.saturating_sub(1))?,
            Action::ZoomReset => self.set_zoom(0)?,
            Action::SplitVertical => self.split(Axis::Horizontal)?,
            Action::SplitHorizontal => self.split(Axis::Vertical)?,
            Action::ClosePane => self.close_pane()?,
            Action::FocusNextPane => {
                let tab = self.active_tab_mut();
                tab.layout.focus_next();
                tab.clear_selection();
                self.dirty = true;
            }
            Action::FocusPreviousPane => {
                let tab = self.active_tab_mut();
                tab.layout.focus_previous();
                tab.clear_selection();
                self.dirty = true;
            }
            Action::TogglePalette => {
                self.overlays.toggle_palette();
                self.dirty = true;
            }
            Action::OpenSettings => {
                let skins = self.skin_names();
                self.overlays
                    .toggle_settings_with_skins(&self.config, &skins);
                self.dirty = true;
            }
            Action::NextSkin => self.cycle_skin(true)?,
            Action::PreviousSkin => self.cycle_skin(false)?,
            Action::ToggleTitlebar => self.toggle_module(ModuleId::Titlebar)?,
            Action::ToggleTabBar => self.toggle_module(ModuleId::TabBar)?,
            Action::ToggleMenuBar => self.toggle_module(ModuleId::MenuBar)?,
            Action::ToggleStatusBar => self.toggle_module(ModuleId::StatusBar)?,
            Action::ToggleSidebar => self.toggle_module(ModuleId::Sidebar)?,
            other => self.apply_extra_action(other)?,
        }
        self.ws_maybe_save_restore();
        Ok(())
    }
}
