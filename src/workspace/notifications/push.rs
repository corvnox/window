// SPDX-License-Identifier: GPL-3.0-or-later

//! Notification center mutation.

use super::center::{Notification, NotificationCenter, NotificationKind};
use super::sanitize::sanitize_text;

impl NotificationCenter {
    /// Adds a sanitized bounded notification; quiet bells drop consecutive
    /// duplicate bell entries.
    pub fn push(&mut self, kind: NotificationKind, tab_id: u64, raw: &str) -> bool {
        if !self.enabled {
            return false;
        }
        let text = sanitize_text(raw, 256);
        if text.is_empty() {
            return false;
        }
        if kind == NotificationKind::Bell
            && self.quiet_bells
            && self
                .entries
                .back()
                .is_some_and(|last| last.kind == NotificationKind::Bell && last.tab_id == tab_id)
        {
            return false;
        }
        while self.entries.len() >= self.max_items {
            self.entries.pop_front();
        }
        self.entries.push_back(Notification { kind, tab_id, text });
        true
    }

    /// Clears all entries.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
