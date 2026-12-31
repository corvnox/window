// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu actions and item labels.

/// Action selected from the terminal context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContextMenuAction {
    /// Copy the current selection.
    Copy,
    /// Paste from the system clipboard through the paste-protection flow.
    Paste,
    /// Select the entire visible screen.
    SelectScreen,
    /// Search history and live text in the active pane.
    FindHistory,
    /// Open the hovered hyperlink after confirmation.
    OpenLink,
    /// Copy the hovered hyperlink URI after confirmation.
    CopyLink,
}

pub(super) const ITEMS: [(ContextMenuAction, &str); 4] = [
    (ContextMenuAction::Copy, "Copy"),
    (ContextMenuAction::Paste, "Paste"),
    (ContextMenuAction::SelectScreen, "Select screen"),
    (ContextMenuAction::FindHistory, "Find..."),
];
