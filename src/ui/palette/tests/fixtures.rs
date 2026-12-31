// SPDX-License-Identifier: GPL-3.0-or-later

use crate::input::Action;

use super::super::PaletteState;

pub(super) const ALL_ACTIONS: [Action; 63] = [
    Action::Quit,
    Action::NewTab,
    Action::CloseTab,
    Action::NextTab,
    Action::PreviousTab,
    Action::CopyScreen,
    Action::FindHistory,
    Action::PasteClipboard,
    Action::ToggleFullscreen,
    Action::ZoomIn,
    Action::ZoomOut,
    Action::ZoomReset,
    Action::SplitVertical,
    Action::SplitHorizontal,
    Action::ClosePane,
    Action::FocusNextPane,
    Action::FocusPreviousPane,
    Action::TogglePalette,
    Action::OpenSettings,
    Action::NextSkin,
    Action::PreviousSkin,
    Action::ToggleTitlebar,
    Action::ToggleTabBar,
    Action::ToggleMenuBar,
    Action::ToggleStatusBar,
    Action::ToggleSidebar,
    Action::RenameTab,
    Action::TogglePinTab,
    Action::MoveTabLeft,
    Action::MoveTabRight,
    Action::DetachTab,
    Action::QuickTabSelector,
    Action::NextTabColor,
    Action::ResizePaneLeft,
    Action::ResizePaneRight,
    Action::ResizePaneUp,
    Action::ResizePaneDown,
    Action::TogglePaneZoom,
    Action::SaveLayout,
    Action::CycleSavedLayout,
    Action::PreviousBlock,
    Action::NextBlock,
    Action::CopyBlockCommand,
    Action::CopyBlockOutput,
    Action::JumpBlockPrompt,
    Action::InstallShellIntegration,
    Action::OpenLink,
    Action::CopyLink,
    Action::SearchNext,
    Action::SearchPrevious,
    Action::JumpSearchBlock,
    Action::ToggleCopyMode,
    Action::ToggleQuake,
    Action::ToggleBroadcast,
    Action::ExportScrollback,
    Action::CycleProfile,
    Action::NewTabWithProfile,
    Action::ToggleNotificationCenter,
    Action::GalleryNext,
    Action::GalleryApply,
    Action::SshListProfiles,
    Action::SshNextProfile,
    Action::SshConnect,
];

pub(super) fn opened() -> PaletteState {
    let mut state = PaletteState::default();
    state.open();
    state
}

pub(super) fn type_query(state: &mut PaletteState, text: &str) {
    for ch in text.chars() {
        state.insert_char(ch);
    }
}

pub(super) fn labels(state: &PaletteState) -> Vec<&'static str> {
    state.filtered().iter().map(|c| c.label).collect()
}
