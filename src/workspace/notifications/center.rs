// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded notification/bell center model.

use std::collections::VecDeque;

/// Kind of notification center entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotificationKind {
    /// Kernel notification text.
    Notification,
    /// Bell/attention event.
    Bell,
    /// Local host action status (export, install, confirm).
    Status,
}

/// One sanitized notification entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    /// Entry kind.
    pub kind: NotificationKind,
    /// Tab id source (0 for host status).
    pub tab_id: u64,
    /// Sanitized bounded text.
    pub text: String,
}

/// Bounded notification center for bell/notification/status messages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationCenter {
    pub(super) entries: VecDeque<Notification>,
    pub(super) max_items: usize,
    pub(super) quiet_bells: bool,
    visible: bool,
    pub(super) enabled: bool,
}

impl NotificationCenter {
    /// Creates a bounded center from configuration.
    #[must_use]
    pub fn new(max_items: usize, quiet_bells: bool, enabled: bool) -> Self {
        Self {
            entries: VecDeque::new(),
            max_items: max_items.max(1),
            quiet_bells,
            visible: false,
            enabled,
        }
    }

    /// Number of retained notifications.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the center is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Entries newest last.
    #[must_use]
    pub fn entries(&self) -> &VecDeque<Notification> {
        &self.entries
    }

    /// Whether center overlay is visible.
    #[must_use]
    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    /// Toggles visibility, returning the new state.
    pub fn toggle(&mut self) -> bool {
        self.visible = !self.visible;
        self.visible
    }

    /// Hides the center.
    pub fn close(&mut self) {
        self.visible = false;
    }

    /// Whether `enabled` allows recording.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }
}
