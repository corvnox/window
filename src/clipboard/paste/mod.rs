// SPDX-License-Identifier: GPL-3.0-or-later

//! Paste protection: multi-line, control-character and size risk assessment.
//!
//! The assessment runs before clipboard text is sent to the PTY regardless of
//! bracketed paste mode: bracketed paste only stops applications from treating
//! pasted text as keystrokes, it does not make CR/LF or escapes safe.

mod risk;

pub use risk::{MAX_UNCONFIRMED_PASTE_BYTES, PasteRisk};

#[cfg(test)]
mod tests;
