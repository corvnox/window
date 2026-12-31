// SPDX-License-Identifier: GPL-3.0-or-later

//! Quick tab selector state and bounded navigation.

/// Quick tab selector overlay state for overflowed tab strips.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickSelector {
    open: bool,
    selected: usize,
    max_entries: usize,
}

impl QuickSelector {
    /// Creates a closed selector showing at most `max_entries` tabs.
    #[must_use]
    pub fn new(max_entries: usize) -> Self {
        Self {
            open: false,
            selected: 0,
            max_entries: max_entries.max(1),
        }
    }

    /// Whether the selector is visible.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Current selected entry clamped to the visible list.
    #[must_use]
    pub fn selected(&self, count: usize) -> usize {
        self.selected.min(count.saturating_sub(1))
    }

    /// Maximum entries displayed in one selector page.
    #[must_use]
    pub const fn max_entries(&self) -> usize {
        self.max_entries
    }

    /// Opens the selector positioned on `current` within `count` tabs.
    pub fn open_at(&mut self, current: usize, count: usize) {
        self.open = true;
        self.selected = if count == 0 {
            0
        } else {
            current.min(count - 1)
        };
    }

    /// Closes the selector.
    pub fn close(&mut self) {
        self.open = false;
        self.selected = 0;
    }

    /// Toggles the selector, returning its new open state.
    pub fn toggle(&mut self, current: usize, count: usize) -> bool {
        if self.open {
            self.close();
        } else {
            self.open_at(current, count);
        }
        self.open
    }

    /// Moves selection down/up with wrap; returns the selected index.
    pub fn step(&mut self, count: usize, forward: bool) -> Option<usize> {
        if !self.open || count == 0 {
            return None;
        }
        let current = self.selected(count);
        let next = if forward {
            (current + 1) % count
        } else {
            (current + count - 1) % count
        };
        self.selected = next;
        Some(next)
    }

    /// Visible page start index for pagination within the entry limit.
    #[must_use]
    pub fn page_start(&self, count: usize) -> usize {
        let selected = self.selected(count);
        if count <= self.max_entries {
            return 0;
        }
        selected
            .saturating_sub(self.max_entries / 2)
            .min(count - self.max_entries)
    }
}
