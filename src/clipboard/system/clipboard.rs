// SPDX-License-Identifier: GPL-3.0-or-later

//! Lazy OS clipboard handle with bounded text operations.

use std::fmt;

use super::error::ClipboardError;

/// Maximum clipboard text payload in bytes (1 MiB).
pub const MAX_CLIPBOARD_TEXT_BYTES: usize = corvnox_input::MAX_PASTE_BYTES;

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

    pub(super) fn check_size(len: usize) -> Result<(), ClipboardError> {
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
