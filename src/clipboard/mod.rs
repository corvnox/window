// SPDX-License-Identifier: GPL-3.0-or-later

//! Clipboard access, OSC 52 policy and paste protection.
//!
//! [`system`] wraps the OS clipboard lazily with a 1 MiB text cap; [`osc52`]
//! implements strict, bounded base64 decoding and the deny-by-default
//! clipboard protocol policy; [`paste`] classifies unsafe pastes.

mod osc52;
mod paste;
mod system;

pub use osc52::{
    MAX_OSC52_DECODED_BYTES, Osc52Error, Osc52Write, decode_base64, decode_osc52_text,
    empty_read_reply, plan_osc52_read, plan_osc52_write, sanitize_clipboard_text,
};
pub use paste::{MAX_UNCONFIRMED_PASTE_BYTES, PasteRisk};
pub use system::{Clipboard, ClipboardError, MAX_CLIPBOARD_TEXT_BYTES};
