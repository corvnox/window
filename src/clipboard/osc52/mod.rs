// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC 52 clipboard policy: strict bounded base64 decoding and safe replies.

mod base64;
mod error;
mod policy;
mod text;

pub use base64::decode_base64;
pub use error::Osc52Error;
pub use policy::{
    MAX_OSC52_DECODED_BYTES, Osc52Write, empty_read_reply, plan_osc52_read, plan_osc52_write,
};
pub use text::{decode_osc52_text, sanitize_clipboard_text};

#[cfg(test)]
mod tests;
