// SPDX-License-Identifier: GPL-3.0-or-later

//! Increment and decrement adjustments for settings rows.

use super::state::SettingsState;

impl SettingsState {
    /// Adjusts the selected field by `delta`, clamping numeric fields to their
    /// valid ranges and cycling enum fields; boolean rows are unchanged here
    /// (use [`Self::toggle`]).
    pub fn adjust(&mut self, delta: i32) {
        let field = self.current_field();
        let _ = self.adjust_scalar(field, delta);
    }

    /// Increments (or cycles forward) the selected field by one step.
    pub fn increment(&mut self) {
        self.adjust(1);
    }

    /// Decrements (or cycles backward) the selected field by one step.
    pub fn decrement(&mut self) {
        self.adjust(-1);
    }
}
