// SPDX-License-Identifier: GPL-3.0-or-later

//! Field selection and navigation.

use super::field::SettingsField;
use super::state::SettingsState;

impl SettingsState {
    /// Number of editable fields.
    #[must_use]
    pub const fn field_count(&self) -> usize {
        SettingsField::ALL.len()
    }

    /// Selected row index clamped to the field list.
    #[must_use]
    pub fn selected(&self) -> usize {
        self.selected.min(self.field_count() - 1)
    }

    /// Currently selected field; out-of-range selections clamp to the last row.
    #[must_use]
    pub fn current_field(&self) -> SettingsField {
        SettingsField::ALL[self.selected()]
    }

    /// Field at row `index`, clamped to the last row.
    #[must_use]
    pub fn field_at(&self, index: usize) -> SettingsField {
        SettingsField::ALL[index.min(self.field_count() - 1)]
    }

    /// Selects the next field, wrapping past the last row.
    pub fn next_field(&mut self) {
        self.selected = (self.selected() + 1) % self.field_count();
    }

    /// Selects the previous field, wrapping before the first row.
    pub fn previous_field(&mut self) {
        let last = self.field_count() - 1;
        self.selected = (self.selected() + last) % self.field_count();
    }
}
