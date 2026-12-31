// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu entries for link actions.

/// Link-specific context menu actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LinkMenuAction {
    /// Open the hovered link after confirmation.
    Open,
    /// Copy the hovered link URI after confirmation.
    Copy,
}

/// Returns context menu link entries when a link URI is hovered and accepted.
#[must_use]
pub fn link_menu_items(uri: Option<&str>) -> Vec<(LinkMenuAction, &'static str)> {
    if uri.is_none() {
        return Vec::new();
    }
    vec![
        (LinkMenuAction::Open, "Open link"),
        (LinkMenuAction::Copy, "Copy link"),
    ]
}
