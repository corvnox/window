// SPDX-License-Identifier: GPL-3.0-or-later

//! Clipboard paste risk classification.

/// Maximum paste size sent directly without confirmation (256 KiB).
pub const MAX_UNCONFIRMED_PASTE_BYTES: usize = 256 * 1024;

/// Risk classification for one clipboard paste.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PasteRisk {
    /// Text contains CR or LF line endings (CRLF counts once).
    pub multiline: bool,
    /// Text contains control characters other than line endings.
    pub control: bool,
    /// Text is larger than [`MAX_UNCONFIRMED_PASTE_BYTES`].
    pub large: bool,
    /// Payload length in bytes.
    pub bytes: usize,
}

impl PasteRisk {
    /// Assesses `text` for paste safety.
    #[must_use]
    pub fn assess(text: &str) -> Self {
        let multiline = text.bytes().any(|byte| byte == b'\n' || byte == b'\r');
        let control = text
            .chars()
            .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\r'));
        Self {
            multiline,
            control,
            large: text.len() > MAX_UNCONFIRMED_PASTE_BYTES,
            bytes: text.len(),
        }
    }

    /// Whether the paste needs explicit user confirmation.
    #[must_use]
    pub const fn requires_confirmation(self) -> bool {
        self.multiline || self.control || self.large
    }

    /// Human-readable reason list for the confirmation modal.
    #[must_use]
    pub fn reasons(self) -> Vec<&'static str> {
        let mut reasons = Vec::new();
        if self.multiline {
            reasons.push("multiline (CR/LF)");
        }
        if self.control {
            reasons.push("control characters");
        }
        if self.large {
            reasons.push("large payload");
        }
        reasons
    }
}
