// SPDX-License-Identifier: GPL-3.0-or-later

//! Dispatch for Fase 1 actions not covered by the original action match.

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::input::Action;
use crate::workspace::panes::Direction;

impl AppState {
    pub(crate) fn apply_extra_action(&mut self, action: Action) -> Result<(), WindowError> {
        match action {
            Action::RenameTab => self.ws_rename_tab(),
            Action::TogglePinTab => self.ws_toggle_pin_tab(),
            Action::MoveTabLeft => self.ws_move_tab(false),
            Action::MoveTabRight => self.ws_move_tab(true),
            Action::DetachTab => self.ws_detach_tab(),
            Action::QuickTabSelector => self.ws_quick_selector(),
            Action::NextTabColor => self.ws_next_tab_color(),
            Action::ResizePaneLeft => self.ws_resize_pane(Direction::Left)?,
            Action::ResizePaneRight => self.ws_resize_pane(Direction::Right)?,
            Action::ResizePaneUp => self.ws_resize_pane(Direction::Up)?,
            Action::ResizePaneDown => self.ws_resize_pane(Direction::Down)?,
            Action::TogglePaneZoom => self.ws_toggle_pane_zoom()?,
            Action::SaveLayout => self.ws_save_layout()?,
            Action::CycleSavedLayout => self.ws_cycle_saved_layout()?,
            Action::PreviousBlock => self.ws_select_block(false),
            Action::NextBlock => self.ws_select_block(true),
            Action::CopyBlockCommand => self.ws_copy_block(true)?,
            Action::CopyBlockOutput => self.ws_copy_block(false)?,
            Action::JumpBlockPrompt => self.ws_jump_block_prompt()?,
            Action::InstallShellIntegration => self.ws_install_shell(),
            Action::OpenLink => self.ws_link_action(true)?,
            Action::CopyLink => self.ws_link_action(false)?,
            Action::SearchNext => self.ws_search_step(true)?,
            Action::SearchPrevious => self.ws_search_step(false)?,
            Action::JumpSearchBlock => self.ws_jump_search_block()?,
            Action::ToggleCopyMode => self.ws_toggle_copy_mode()?,
            Action::ToggleQuake => self.ws_toggle_quake(),
            Action::ToggleBroadcast => self.ws_toggle_broadcast(),
            Action::ExportScrollback => self.ws_export_scrollback()?,
            Action::CycleProfile => self.ws_cycle_profile(),
            Action::NewTabWithProfile => self.ws_new_tab_with_profile()?,
            Action::ToggleNotificationCenter => self.ws_toggle_notification_center(),
            Action::GalleryNext => self.ws_gallery_next()?,
            Action::GalleryApply => self.ws_gallery_apply()?,
            Action::SshListProfiles => self.ws_ssh_list(),
            Action::SshNextProfile => self.ws_ssh_next_profile(),
            Action::SshConnect => self.ws_ssh_connect(),
            _ => {}
        }
        self.ws_maybe_save_restore();
        Ok(())
    }
}
