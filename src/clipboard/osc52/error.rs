// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC 52 decoding and size errors.

use std::fmt;

/// OSC 52 decoding failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Osc52Error {
    /// Encoded or decoded payload exceeds the configured cap.
    TooLarge {
        /// Observed payload length in bytes.
        len: usize,
        /// Maximum accepted length in bytes.
        limit: usize,
    },
    /// Payload is not valid standard base64.
    InvalidBase64,
    /// Decoded bytes are not valid UTF-8.
    InvalidUtf8,
}

impl fmt::Display for Osc52Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { len, limit } => {
                write!(f, "OSC 52 payload is {len} bytes, limit is {limit} bytes")
            }
            Self::InvalidBase64 => f.write_str("OSC 52 payload is not valid base64"),
            Self::InvalidUtf8 => f.write_str("OSC 52 payload is not valid UTF-8"),
        }
    }
}

impl std::error::Error for Osc52Error {}
