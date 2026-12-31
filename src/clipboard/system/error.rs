// SPDX-License-Identifier: GPL-3.0-or-later

//! Clipboard operation errors.

use std::fmt;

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
