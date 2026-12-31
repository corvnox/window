// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane context menu action model.

use crate::config::PanesConfig;

/// Actions available in a pane context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaneMenuAction {
    /// Split vertically (side by side).
    SplitVertical,
    /// Split horizontally (stacked).
    SplitHorizontal,
    /// Toggle per-pane zoom.
    ToggleZoom,
    /// Resize divider left.
    ResizeLeft,
    /// Resize divider right.
    ResizeRight,
    /// Close the pane.
    ClosePane,
}

/// Builds bounded pane menu entries with enabled flags.
#[must_use]
pub fn pane_menu_items(config: &PanesConfig) -> Vec<(PaneMenuAction, &'static str, bool)> {
    vec![
        (PaneMenuAction::SplitVertical, "Split vertical", true),
        (PaneMenuAction::SplitHorizontal, "Split horizontal", true),
        (
            PaneMenuAction::ToggleZoom,
            "Toggle pane zoom",
            config.per_pane_zoom,
        ),
        (PaneMenuAction::ResizeLeft, "Resize pane left", true),
        (PaneMenuAction::ResizeRight, "Resize pane right", true),
        (PaneMenuAction::ClosePane, "Close pane", true),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pane_menu_entries_reflect_zoom_config() {
        let enabled = PanesConfig::default();
        let items = pane_menu_items(&enabled);
        assert_eq!(items.len(), 6);
        assert!(items[2].2);
        let disabled = PanesConfig {
            per_pane_zoom: false,
            ..PanesConfig::default()
        };
        assert!(!pane_menu_items(&disabled)[2].2);
    }
}
