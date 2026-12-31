// SPDX-License-Identifier: GPL-3.0-or-later

//! Stable command palette catalog covering every host action once.

use crate::input::Action;

use super::command::Command;

macro_rules! commands {
    ($($action:ident: $label:literal, $name:literal, $shortcut:literal, $desc:literal;)+) => {
        [$(Command {
            action: Action::$action,
            label: $label,
            name: $name,
            shortcut: $shortcut,
            description: $desc,
        }),+]
    };
}

/// Palette catalog in stable display order: every [`Action`] variant once.
pub const COMMANDS: [Command; 63] = commands! {
    Quit: "Quit", "Quit", "Ctrl+Shift+Q", "Exit the application";
    NewTab: "New Tab", "NewTab", "Ctrl+Shift+T", "Open a shell tab";
    CloseTab: "Close Tab", "CloseTab", "Ctrl+Shift+W", "Close the active tab";
    NextTab: "Next Tab", "NextTab", "Ctrl+Tab", "Focus the next tab";
    PreviousTab: "Previous Tab", "PreviousTab", "Ctrl+Shift+Tab", "Focus the previous tab";
    CopyScreen: "Copy Screen", "CopyScreen", "Ctrl+Shift+C", "Copy selection or screen";
    FindHistory: "Find History", "FindHistory", "Ctrl+Shift+F", "Search scrollback";
    PasteClipboard: "Paste", "PasteClipboard", "Ctrl+Shift+V", "Paste protected clipboard text";
    ToggleFullscreen: "Toggle Fullscreen", "ToggleFullscreen", "F11", "Toggle fullscreen";
    ZoomIn: "Zoom In", "ZoomIn", "Ctrl+Shift+=", "Increase font zoom";
    ZoomOut: "Zoom Out", "ZoomOut", "Ctrl+Shift+-", "Decrease font zoom";
    ZoomReset: "Zoom Reset", "ZoomReset", "Ctrl+Shift+0", "Reset font zoom";
    SplitVertical: "Split Vertical", "SplitVertical", "Ctrl+Shift+D", "Split pane side by side";
    SplitHorizontal: "Split Horizontal", "SplitHorizontal", "Ctrl+Shift+E", "Split pane stacked";
    ClosePane: "Close Pane", "ClosePane", "Ctrl+Shift+X", "Close active pane";
    FocusNextPane: "Focus Next Pane", "FocusNextPane", "Ctrl+Shift+]", "Focus next pane";
    FocusPreviousPane: "Focus Previous Pane", "FocusPreviousPane", "Ctrl+Shift+[", "Focus previous pane";
    TogglePalette: "Toggle Command Palette", "TogglePalette", "Ctrl+Shift+P", "Show or hide palette";
    OpenSettings: "Open Settings", "OpenSettings", "Ctrl+Shift+,", "Edit configuration";
    NextSkin: "Next Interface Skin", "NextSkin", "Ctrl+Alt+]", "Cycle UI skin";
    PreviousSkin: "Previous Interface Skin", "PreviousSkin", "Ctrl+Alt+[", "Cycle UI skin back";
    ToggleTitlebar: "Modules: Titlebar", "ToggleTitlebar", "Ctrl+Alt+H", "Toggle titlebar module";
    ToggleTabBar: "Modules: Tab bar", "ToggleTabBar", "Ctrl+Alt+T", "Toggle tab bar module";
    ToggleMenuBar: "Modules: Menu bar", "ToggleMenuBar", "Ctrl+Alt+M", "Toggle menu module";
    ToggleStatusBar: "Modules: Status bar", "ToggleStatusBar", "Ctrl+Alt+S", "Toggle status module";
    ToggleSidebar: "Modules: Sidebar", "ToggleSidebar", "Ctrl+Alt+B", "Toggle sidebar module";
    RenameTab: "Rename Tab", "RenameTab", "F2", "Override active tab title";
    TogglePinTab: "Pin/Unpin Tab", "TogglePinTab", "", "Protect active tab from closing";
    MoveTabLeft: "Move Tab Left", "MoveTabLeft", "", "Reorder active tab left";
    MoveTabRight: "Move Tab Right", "MoveTabRight", "", "Reorder active tab right";
    DetachTab: "Detach Tab", "DetachTab", "", "Open active tab in a new window";
    QuickTabSelector: "Quick Tab Selector", "QuickTabSelector", "", "Pick a tab from overflow list";
    NextTabColor: "Cycle Tab Color", "NextTabColor", "", "Set manual tab color override";
    ResizePaneLeft: "Resize Pane Left", "ResizePaneLeft", "", "Move active split divider left";
    ResizePaneRight: "Resize Pane Right", "ResizePaneRight", "", "Move active split divider right";
    ResizePaneUp: "Resize Pane Up", "ResizePaneUp", "", "Move active split divider up";
    ResizePaneDown: "Resize Pane Down", "ResizePaneDown", "", "Move active split divider down";
    TogglePaneZoom: "Toggle Pane Zoom", "TogglePaneZoom", "", "Zoom active pane only";
    SaveLayout: "Save Layout", "SaveLayout", "", "Save active tab pane layout";
    CycleSavedLayout: "Cycle Saved Layout", "CycleSavedLayout", "", "Apply next saved layout";
    PreviousBlock: "Previous Command Block", "PreviousBlock", "", "Jump to previous prompt block";
    NextBlock: "Next Command Block", "NextBlock", "", "Jump to next prompt block";
    CopyBlockCommand: "Copy Block Command", "CopyBlockCommand", "", "Copy selected block command";
    CopyBlockOutput: "Copy Block Output", "CopyBlockOutput", "", "Copy selected block output";
    JumpBlockPrompt: "Jump To Block Prompt", "JumpBlockPrompt", "", "Scroll to selected block prompt";
    InstallShellIntegration: "Install Shell Integration", "InstallShellIntegration", "", "Copy shell and terminfo assets";
    OpenLink: "Open Link", "OpenLink", "", "Open confirmed hyperlink";
    CopyLink: "Copy Link", "CopyLink", "", "Copy confirmed hyperlink";
    SearchNext: "Search Next", "SearchNext", "F3", "Find newer search match";
    SearchPrevious: "Search Previous", "SearchPrevious", "Shift+F3", "Find older search match";
    JumpSearchBlock: "Jump To Command Block", "JumpSearchBlock", "", "Jump to selected command block";
    ToggleCopyMode: "Toggle Copy Mode", "ToggleCopyMode", "", "Keyboard selection mode";
    ToggleQuake: "Toggle Quick Terminal", "ToggleQuake", "", "Show or hide dropdown terminal";
    ToggleBroadcast: "Toggle Broadcast Input", "ToggleBroadcast", "", "Send input to visible panes";
    ExportScrollback: "Export Scrollback", "ExportScrollback", "", "Save sanitized scrollback text";
    CycleProfile: "Cycle Terminal Profile", "CycleProfile", "", "Select next terminal profile";
    NewTabWithProfile: "Open Profile Tab", "NewTabWithProfile", "", "Open tab with active profile";
    ToggleNotificationCenter: "Notification Center", "ToggleNotificationCenter", "", "Show notifications and bells";
    GalleryNext: "Next Theme Preview", "GalleryNext", "", "Preview next theme/skin";
    GalleryApply: "Apply Theme Preview", "GalleryApply", "", "Apply previewed theme/skin";
    SshListProfiles: "SSH: List Profiles", "SshListProfiles", "", "Query optional corvnox-ssh helper";
    SshNextProfile: "SSH: Next Profile", "SshNextProfile", "", "Select next SSH helper profile";
    SshConnect: "SSH: Connect Profile", "SshConnect", "", "Connect selected profile after confirmation";
};
