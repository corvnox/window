// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH panel profile selection updates.

use super::model::{SshPanel, SshProfile};

impl SshPanel {
    /// Replaces the profile list from helper output; returns true if non-empty.
    pub fn set_profiles(&mut self, profiles: Vec<SshProfile>) -> bool {
        self.profiles = profiles;
        self.selected = 0;
        !self.profiles.is_empty()
    }

    /// Currently selected profile name.
    #[must_use]
    pub fn selected(&self) -> Option<&SshProfile> {
        self.profiles.get(self.selected)
    }

    /// Cycles the selected profile index.
    pub fn next_profile(&mut self) -> Option<&SshProfile> {
        if self.profiles.is_empty() {
            return None;
        }
        self.selected = (self.selected + 1) % self.profiles.len();
        self.profiles.get(self.selected)
    }
}
