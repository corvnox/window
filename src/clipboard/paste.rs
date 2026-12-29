// SPDX-License-Identifier: GPL-3.0-or-later

//! Paste protection: multi-line, control-character and size risk assessment.
//!
//! The assessment runs before clipboard text is sent to the PTY regardless of
//! bracketed paste mode: bracketed paste only stops applications from treating
//! pasted text as keystrokes, it does not make CR/LF or escapes safe.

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_line_printable_text_is_safe() {
        let risk = PasteRisk::assess("ls -la /tmp/file.txt");
        assert!(!risk.requires_confirmation());
        assert!(!risk.multiline);
        assert!(!risk.control);
        assert!(!risk.large);
        assert_eq!(risk.bytes, 20);
        assert!(risk.reasons().is_empty());
        assert!(!PasteRisk::assess("").requires_confirmation());
        assert!(!PasteRisk::assess("héllo 世界").requires_confirmation());
    }

    #[test]
    fn cr_lf_crlf_and_control_characters_require_confirmation() {
        for text in ["a\nb", "a\rb", "a\r\nb", "\n"] {
            let risk = PasteRisk::assess(text);
            assert!(risk.multiline, "{text:?}");
            assert!(risk.requires_confirmation(), "{text:?}");
            assert!(risk.reasons().contains(&"multiline (CR/LF)"));
        }
        for text in ["a\u{1b}[31mb", "a\tb", "a\u{0}b", "a\u{7f}b", "a\u{9b}b"] {
            let risk = PasteRisk::assess(text);
            assert!(risk.control, "{text:?}");
            assert!(risk.requires_confirmation(), "{text:?}");
            assert!(risk.reasons().contains(&"control characters"));
        }
        let both = PasteRisk::assess("echo hi\r\n\u{1b}[0m");
        assert!(both.multiline && both.control);
        assert_eq!(both.reasons().len(), 2);
    }

    #[test]
    fn size_cap_is_exactly_256_kib() {
        assert_eq!(MAX_UNCONFIRMED_PASTE_BYTES, 262_144);
        let at_limit = "a".repeat(MAX_UNCONFIRMED_PASTE_BYTES);
        let risk = PasteRisk::assess(&at_limit);
        assert!(!risk.large);
        assert!(!risk.requires_confirmation());
        let over = "a".repeat(MAX_UNCONFIRMED_PASTE_BYTES + 1);
        let risk = PasteRisk::assess(&over);
        assert!(risk.large);
        assert!(risk.requires_confirmation());
        assert_eq!(risk.bytes, MAX_UNCONFIRMED_PASTE_BYTES + 1);
        assert!(risk.reasons().contains(&"large payload"));
    }
}
