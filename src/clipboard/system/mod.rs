// SPDX-License-Identifier: GPL-3.0-or-later

//! UTF-8 system clipboard access with a bounded paste size.

mod clipboard;
mod error;

pub use clipboard::{Clipboard, MAX_CLIPBOARD_TEXT_BYTES};
pub use error::ClipboardError;

#[cfg(test)]
mod tests;
