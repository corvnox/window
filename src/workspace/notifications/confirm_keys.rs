// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirmation key handling.

use super::confirm::{ConfirmOutcome, ConfirmState};

impl ConfirmState {
    /// Handles a confirmation key; `confirm` is true for Enter/y, false for
    /// Escape/n and `None` for other keys.
    pub fn handle_key(&mut self, confirm: Option<bool>) -> ConfirmOutcome {
        let Some(action) = confirm else {
            return if self.pending.is_some() {
                ConfirmOutcome::Handled
            } else {
                ConfirmOutcome::None
            };
        };
        let Some((kind, _)) = self.pending.take() else {
            return ConfirmOutcome::None;
        };
        if action {
            ConfirmOutcome::Confirmed(kind)
        } else {
            ConfirmOutcome::Cancelled
        }
    }

    /// Cancels any pending confirmation.
    pub fn cancel(&mut self) {
        self.pending = None;
    }
}
