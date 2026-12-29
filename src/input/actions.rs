// SPDX-License-Identifier: GPL-3.0-or-later

//! Host-level actions resolved from keyboard shortcuts.

/// A user-triggered window or terminal action.
///
/// Actions are produced by [`super::shortcuts::resolve`] and consumed by the
/// application event loop. They are intentionally independent of any specific
/// key binding so the UI and tests can dispatch them directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// Exit the application.
    Quit,
    /// Open a new terminal tab.
    NewTab,
    /// Close the focused tab.
    CloseTab,
    /// Focus the next tab.
    NextTab,
    /// Focus the previous tab.
    PreviousTab,
    /// Copy the visible screen selection or full screen to the clipboard.
    CopyScreen,
    /// Search the active pane history and live rows.
    FindHistory,
    /// Paste clipboard text into the focused pane.
    PasteClipboard,
    /// Toggle the window fullscreen state.
    ToggleFullscreen,
    /// Increase the terminal font or cell size.
    ZoomIn,
    /// Decrease the terminal font or cell size.
    ZoomOut,
    /// Restore the default terminal font or cell size.
    ZoomReset,
    /// Split the focused pane vertically (side by side).
    SplitVertical,
    /// Split the focused pane horizontally (stacked).
    SplitHorizontal,
    /// Close the focused pane.
    ClosePane,
    /// Focus the next pane in the layout.
    FocusNextPane,
    /// Focus the previous pane in the layout.
    FocusPreviousPane,
    /// Open or close the command palette.
    TogglePalette,
    /// Open or close the settings modal.
    OpenSettings,
    /// Switch to the next interchangeable UI skin.
    NextSkin,
    /// Switch to the previous interchangeable UI skin.
    PreviousSkin,
    /// Attach or detach the titlebar module.
    ToggleTitlebar,
    /// Attach or detach the tab bar module.
    ToggleTabBar,
    /// Attach or detach the menu bar module.
    ToggleMenuBar,
    /// Attach or detach the status bar module.
    ToggleStatusBar,
    /// Attach or detach the sidebar module.
    ToggleSidebar,
}
