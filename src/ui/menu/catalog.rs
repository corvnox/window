// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in menu group catalog.

use corvnox_skins::MenuCommand;

use super::group::MenuGroup;

pub(super) static GROUPS: [MenuGroup; 12] = [
    MenuGroup {
        title: "File",
        commands: &[
            MenuCommand::NewTab,
            MenuCommand::CloseTab,
            MenuCommand::Quit,
        ],
    },
    MenuGroup {
        title: "Shell",
        commands: &[
            MenuCommand::NewTab,
            MenuCommand::NextTab,
            MenuCommand::PreviousTab,
            MenuCommand::CloseTab,
        ],
    },
    MenuGroup {
        title: "Edit",
        commands: &[MenuCommand::Copy, MenuCommand::Paste],
    },
    MenuGroup {
        title: "View",
        commands: &[
            MenuCommand::TogglePalette,
            MenuCommand::OpenSettings,
            MenuCommand::ToggleFullscreen,
        ],
    },
    MenuGroup {
        title: "Tabs",
        commands: &[
            MenuCommand::NewTab,
            MenuCommand::CloseTab,
            MenuCommand::NextTab,
            MenuCommand::PreviousTab,
        ],
    },
    MenuGroup {
        title: "Layout",
        commands: &[
            MenuCommand::SplitVertical,
            MenuCommand::SplitHorizontal,
            MenuCommand::ClosePane,
        ],
    },
    MenuGroup {
        title: "Panes",
        commands: &[
            MenuCommand::SplitVertical,
            MenuCommand::SplitHorizontal,
            MenuCommand::ClosePane,
        ],
    },
    MenuGroup {
        title: "Interface",
        commands: &[MenuCommand::NextSkin, MenuCommand::PreviousSkin],
    },
    MenuGroup {
        title: "Modules",
        commands: &[
            MenuCommand::ToggleTabBar,
            MenuCommand::ToggleMenuBar,
            MenuCommand::ToggleStatusBar,
            MenuCommand::ToggleSidebar,
        ],
    },
    MenuGroup {
        title: "Window",
        commands: &[
            MenuCommand::ToggleFullscreen,
            MenuCommand::NextTab,
            MenuCommand::PreviousTab,
        ],
    },
    MenuGroup {
        title: "iTerm2",
        commands: &[
            MenuCommand::NextSkin,
            MenuCommand::PreviousSkin,
            MenuCommand::OpenSettings,
            MenuCommand::Quit,
        ],
    },
    MenuGroup {
        title: "Help",
        commands: &[MenuCommand::OpenSettings, MenuCommand::Quit],
    },
];
