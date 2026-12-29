// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure state for the unsafe-paste confirmation modal.
//!
//! The modal stores the pending clipboard text plus its [`PasteRisk`] and a
//! bounded, control-escaped preview. Confirmation returns the original text to
//! the event loop; cancellation drops it without touching the PTY.

use crate::clipboard::PasteRisk;

/// Maximum characters shown in the confirmation preview.
const PREVIEW_CHARS: usize = 96;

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

fn preview_text(text: &str) -> String {
    let mut preview = String::new();
    for (count, ch) in text.chars().enumerate() {
        if count >= PREVIEW_CHARS {
            preview.push('…');
            break;
        }
        match ch {
            '\n' => preview.push_str("\\n"),
            '\r' => preview.push_str("\\r"),
            '\t' => preview.push_str("\\t"),
            ch if ch.is_control() => {
                use std::fmt::Write as _;
                let _ = write!(preview, "\\u{{{:x}}}", u32::from(ch));
            }
            ch => preview.push(ch),
        }
    }
    preview
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_escapes_controls_and_truncates() {
        let text = String::from("line1\r\n\u{1b}[31m\tend");
        let preview = preview_text(&text);
        assert_eq!(preview, "line1\\r\\n\\u{1b}[31m\\tend");
        assert!(!preview.contains('\u{1b}'));
        let long = "a".repeat(PREVIEW_CHARS + 10);
        let preview = preview_text(&long);
        assert!(preview.ends_with('…'));
        assert_eq!(preview.chars().count(), PREVIEW_CHARS + 1);
        assert_eq!(preview_text("short"), "short");
    }

    #[test]
    fn open_confirm_take_and_cancel_flow() {
        let mut state = PasteConfirmState::default();
        assert!(!state.is_open());
        assert!(state.risk().is_none());
        assert!(state.text().is_none());
        assert_eq!(state.preview(), "");
        assert!(state.take().is_none());

        let risk = PasteRisk::assess("a\nb");
        state.open("a\nb".to_owned(), risk);
        assert!(state.is_open());
        assert_eq!(state.risk(), Some(risk));
        assert_eq!(state.text(), Some("a\nb"));
        assert_eq!(state.preview(), "a\\nb");
        assert_eq!(state.take(), Some("a\nb".to_owned()));
        assert!(!state.is_open());
        assert!(state.take().is_none());

        state.open("x".to_owned(), PasteRisk::assess("x"));
        state.cancel();
        assert!(!state.is_open());
        assert!(state.text().is_none());
    }
}
