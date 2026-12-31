// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab behavior configuration (`[tabs]`).

use serde::{Deserialize, Serialize};

/// Rename, pin, overflow and detach behavior for tabs.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TabBehaviorConfig {
    /// Allow renaming a tab (manual title override).
    pub rename_enabled: bool,
    /// Maximum renamed title characters (`1..=256`).
    pub max_title_chars: usize,
    /// Pinned tabs cannot be closed by close actions/shortcuts.
    pub pin_blocks_close: bool,
    /// Pinned tabs stay at the left of the strip when reordering.
    pub pin_keep_first: bool,
    /// Scroll/overflow tab strip instead of shrinking to overlap.
    pub overflow_scroll: bool,
    /// Maximum entries in the quick tab selector (`1..=64`).
    pub quick_selector_max: usize,
    /// Allow manual per-tab color overrides (wins over rules).
    pub manual_color_enabled: bool,
    /// Allow detaching a tab into a new window process.
    pub allow_detach: bool,
    /// Spawn the detached process automatically; false returns the command only.
    pub detach_spawn: bool,
}

impl Default for TabBehaviorConfig {
    fn default() -> Self {
        Self {
            rename_enabled: true,
            max_title_chars: 64,
            pin_blocks_close: true,
            pin_keep_first: true,
            overflow_scroll: true,
            quick_selector_max: 12,
            manual_color_enabled: true,
            allow_detach: true,
            detach_spawn: true,
        }
    }
}
