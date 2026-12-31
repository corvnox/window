// SPDX-License-Identifier: GPL-3.0-or-later

//! Menu bar containment, open state and menu command to action mapping.

use winit::dpi::PhysicalPosition;

use corvnox_skins::MenuCommand;

use crate::app::state::AppState;
use crate::input::Action;

impl AppState {
    /// Whether `position` lies in the attached menu bar module.
    #[must_use]
    pub(crate) fn menu_bar_contains(&self, position: PhysicalPosition<f64>) -> bool {
        if self.chrome.menu_bar_height == 0 {
            return false;
        }
        let size = self.window.inner_size();
        self.chrome
            .menu_bar_rect(size.width, size.height)
            .contains_point(position.x, position.y)
    }

    /// Whether a dropdown menu is currently open.
    #[must_use]
    pub(crate) const fn menu_is_open(&self) -> bool {
        self.menu_open.is_some()
    }

    /// Closes any open dropdown menu, marking the frame dirty when needed.
    pub(crate) fn close_menu(&mut self) {
        if self.menu_open.take().is_some() {
            self.dirty = true;
        }
    }
}

/// Maps a skin menu command onto the host action it triggers.
#[must_use]
pub(crate) const fn action_for_menu(command: MenuCommand) -> Action {
    match command {
        MenuCommand::NewTab => Action::NewTab,
        MenuCommand::CloseTab => Action::CloseTab,
        MenuCommand::NextTab => Action::NextTab,
        MenuCommand::PreviousTab => Action::PreviousTab,
        MenuCommand::SplitVertical => Action::SplitVertical,
        MenuCommand::SplitHorizontal => Action::SplitHorizontal,
        MenuCommand::ClosePane => Action::ClosePane,
        MenuCommand::Copy => Action::CopyScreen,
        MenuCommand::Paste => Action::PasteClipboard,
        MenuCommand::TogglePalette => Action::TogglePalette,
        MenuCommand::OpenSettings => Action::OpenSettings,
        MenuCommand::NextSkin => Action::NextSkin,
        MenuCommand::PreviousSkin => Action::PreviousSkin,
        MenuCommand::ToggleTabBar => Action::ToggleTabBar,
        MenuCommand::ToggleMenuBar => Action::ToggleMenuBar,
        MenuCommand::ToggleStatusBar => Action::ToggleStatusBar,
        MenuCommand::ToggleSidebar => Action::ToggleSidebar,
        MenuCommand::ToggleFullscreen => Action::ToggleFullscreen,
        MenuCommand::Quit => Action::Quit,
    }
}
