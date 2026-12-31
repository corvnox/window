// SPDX-License-Identifier: GPL-3.0-or-later

//! Notification center configuration (`[notifications]`).

use serde::{Deserialize, Serialize};

/// Bounded notification/bell center options.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NotificationsConfig {
    /// Collect kernel notifications and bells in the center.
    pub enabled: bool,
    /// Show the bell/notification center indicator in the UI.
    pub center_enabled: bool,
    /// Suppress repeated identical bell entries.
    pub quiet_bells: bool,
    /// Maximum retained notifications (`1..=256`).
    pub max_items: usize,
}

impl Default for NotificationsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            center_enabled: true,
            quiet_bells: true,
            max_items: 64,
        }
    }
}
