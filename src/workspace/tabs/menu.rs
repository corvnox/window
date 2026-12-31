// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab context menu action model.

use crate::config::TabBehaviorConfig;

/// Actions available in a tab context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TabMenuAction {
    /// Rename the tab.
    Rename,
    /// Toggle pinned state.
    TogglePin,
    /// Close the tab.
    Close,
    /// Detach the tab into a new window.
    Detach,
}

/// Builds bounded tab menu entries with enabled flags.
#[must_use]
pub fn tab_menu_items(
    config: &TabBehaviorConfig,
    pinned: bool,
    can_close: bool,
) -> Vec<(TabMenuAction, &'static str, bool)> {
    vec![
        (TabMenuAction::Rename, "Rename tab", config.rename_enabled),
        (
            TabMenuAction::TogglePin,
            if pinned { "Unpin tab" } else { "Pin tab" },
            true,
        ),
        (TabMenuAction::Close, "Close tab", can_close),
        (TabMenuAction::Detach, "Detach tab", config.allow_detach),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_menu_respects_rename_pin_close_and_detach_config() {
        let mut config = TabBehaviorConfig::default();
        let items = tab_menu_items(&config, true, false);
        assert_eq!(items.len(), 4);
        assert_eq!(items[1].1, "Unpin tab");
        assert!(items[0].2);
        assert!(!items[2].2);
        assert!(items[3].2);
        config.rename_enabled = false;
        config.allow_detach = false;
        let items = tab_menu_items(&config, false, true);
        assert!(!items[0].2);
        assert_eq!(items[1].1, "Pin tab");
        assert!(!items[3].2);
    }
}
