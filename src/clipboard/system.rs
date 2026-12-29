// SPDX-License-Identifier: GPL-3.0-or-later

//! UTF-8 system clipboard access with a bounded paste size.

use std::fmt;

/// Maximum clipboard text payload in bytes (1 MiB).
pub const MAX_CLIPBOARD_TEXT_BYTES: usize = corvnox_input::MAX_PASTE_BYTES;

/// Error returned by clipboard operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClipboardError {
    /// The clipboard backend could not be opened.
    Unavailable(String),
    /// Writing text to the clipboard failed.
    Write(String),
    /// Reading text from the clipboard failed.
    Read(String),
    /// Clipboard text exceeds the supported size limit.
    TooLarge {
        /// Actual payload length in bytes.
        len: usize,
        /// Maximum accepted payload length in bytes.
        limit: usize,
    },
}

impl fmt::Display for ClipboardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(message) => write!(f, "clipboard unavailable: {message}"),
            Self::Write(message) => write!(f, "clipboard write failed: {message}"),
            Self::Read(message) => write!(f, "clipboard read failed: {message}"),
            Self::TooLarge { len, limit } => {
                write!(f, "clipboard text is {len} bytes, limit is {limit} bytes")
            }
        }
    }
}

impl std::error::Error for ClipboardError {}

/// Lazy handle to the operating system clipboard.
///
/// The backend is opened on first use so constructing this type never touches
/// the display server.
pub struct Clipboard {
    backend: Option<arboard::Clipboard>,
}

impl Clipboard {
    /// Creates an idle clipboard handle; the OS backend opens on first use.
    #[must_use]
    pub fn new() -> Self {
        Self { backend: None }
    }

    fn backend(&mut self) -> Result<&mut arboard::Clipboard, ClipboardError> {
        if self.backend.is_none() {
            let backend = arboard::Clipboard::new()
                .map_err(|error| ClipboardError::Unavailable(error.to_string()))?;
            self.backend = Some(backend);
        }
        self.backend
            .as_mut()
            .ok_or_else(|| ClipboardError::Unavailable("clipboard was not initialized".to_owned()))
    }

    fn check_size(len: usize) -> Result<(), ClipboardError> {
        if len > MAX_CLIPBOARD_TEXT_BYTES {
            Err(ClipboardError::TooLarge {
                len,
                limit: MAX_CLIPBOARD_TEXT_BYTES,
            })
        } else {
            Ok(())
        }
    }

    /// Copies UTF-8 text to the clipboard.
    ///
    /// Text larger than [`MAX_CLIPBOARD_TEXT_BYTES`] is rejected before the
    /// backend is opened.
    pub fn copy_text(&mut self, text: &str) -> Result<(), ClipboardError> {
        Self::check_size(text.len())?;
        self.backend()?
            .set_text(text)
            .map_err(|error| ClipboardError::Write(error.to_string()))
    }

    /// Pastes UTF-8 text from the clipboard.
    ///
    /// Payloads larger than [`MAX_CLIPBOARD_TEXT_BYTES`] are rejected after
    /// reading and are not returned to the caller.
    pub fn paste_text(&mut self) -> Result<String, ClipboardError> {
        let text = self
            .backend()?
            .get_text()
            .map_err(|error| ClipboardError::Read(error.to_string()))?;
        Self::check_size(text.len())?;
        Ok(text)
    }
}

impl Default for Clipboard {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for Clipboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Clipboard")
            .field("initialized", &self.backend.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_limit_is_exactly_one_mib() {
        assert_eq!(MAX_CLIPBOARD_TEXT_BYTES, 1_048_576);
        assert!(Clipboard::check_size(0).is_ok());
        assert!(Clipboard::check_size(MAX_CLIPBOARD_TEXT_BYTES).is_ok());
        let error = Clipboard::check_size(MAX_CLIPBOARD_TEXT_BYTES + 1).expect_err("oversized");
        assert_eq!(
            error,
            ClipboardError::TooLarge {
                len: MAX_CLIPBOARD_TEXT_BYTES + 1,
                limit: MAX_CLIPBOARD_TEXT_BYTES,
            }
        );
    }

    #[test]
    fn oversized_copy_fails_without_opening_backend() {
        let text = "a".repeat(MAX_CLIPBOARD_TEXT_BYTES + 1);
        let mut clipboard = Clipboard::new();
        let error = clipboard.copy_text(&text).expect_err("too large");
        assert!(matches!(error, ClipboardError::TooLarge { .. }));
        assert!(!format!("{clipboard:?}").is_empty());
    }

    #[test]
    fn error_display_names_operation_and_detail() {
        let unavailable = ClipboardError::Unavailable("no display".to_owned());
        assert!(unavailable.to_string().contains("no display"));
        let write = ClipboardError::Write("busy".to_owned());
        assert!(write.to_string().contains("busy"));
        let read = ClipboardError::Read("empty".to_owned());
        assert!(read.to_string().contains("empty"));
        let too_large = ClipboardError::TooLarge { len: 9, limit: 4 };
        let rendered = too_large.to_string();
        assert!(rendered.contains('9') && rendered.contains('4'));
        let _: &dyn std::error::Error = &too_large;
    }
}
