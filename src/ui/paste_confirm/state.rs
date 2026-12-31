// SPDX-License-Identifier: GPL-3.0-or-later

//! Pending paste confirmation state and transitions.

use crate::clipboard::PasteRisk;

use super::preview::preview_text;

/// Pending unsafe-paste confirmation state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PasteConfirmState {
    pending: Option<PendingPaste>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PendingPaste {
    text: String,
    risk: PasteRisk,
    preview: String,
}

impl PasteConfirmState {
    /// Opens the confirmation modal for `text` with its assessed `risk`.
    pub fn open(&mut self, text: String, risk: PasteRisk) {
        let preview = preview_text(&text);
        self.pending = Some(PendingPaste {
            text,
            risk,
            preview,
        });
    }

    /// Cancels the pending paste, discarding its text.
    pub fn cancel(&mut self) {
        self.pending = None;
    }

    /// Whether a confirmation is pending.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.pending.is_some()
    }

    /// Risk classification of the pending paste.
    #[must_use]
    pub fn risk(&self) -> Option<PasteRisk> {
        self.pending.as_ref().map(|pending| pending.risk)
    }

    /// Bounded, control-escaped preview of the pending paste (empty if closed).
    #[must_use]
    pub fn preview(&self) -> &str {
        self.pending
            .as_ref()
            .map_or("", |pending| pending.preview.as_str())
    }

    /// Pending clipboard text, if any.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        self.pending.as_ref().map(|pending| pending.text.as_str())
    }

    /// Takes and clears the pending text, confirming the paste.
    pub fn take(&mut self) -> Option<String> {
        self.pending.take().map(|pending| pending.text)
    }
}
