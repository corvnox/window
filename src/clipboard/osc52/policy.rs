// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC 52 read and write policy decisions.

use crate::config::ClipboardConfig;

use super::super::MAX_CLIPBOARD_TEXT_BYTES;
use super::error::Osc52Error;
use super::text::decode_osc52_text;

/// Maximum decoded OSC 52 payload in bytes (1 MiB).
pub const MAX_OSC52_DECODED_BYTES: usize = MAX_CLIPBOARD_TEXT_BYTES;

/// Policy decision for one OSC 52 clipboard write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Osc52Write {
    /// Disabled by config or unsupported selection; no side effect.
    Denied,
    /// Allowed write with sanitized UTF-8 text.
    Write(String),
    /// Allowed by policy but the payload was rejected.
    Rejected(Osc52Error),
}

/// Decides whether `selection` may write `payload` under `config`.
///
/// Only selections `c` (clipboard) and `p` (primary) are accepted; every other
/// selection is denied. Decoding is bounded by [`MAX_OSC52_DECODED_BYTES`].
#[must_use]
pub fn plan_osc52_write(selection: u8, payload: &[u8], config: ClipboardConfig) -> Osc52Write {
    if !config.osc52_write || !is_supported_selection(selection) {
        return Osc52Write::Denied;
    }
    match decode_osc52_text(payload, MAX_OSC52_DECODED_BYTES) {
        Ok(text) => Osc52Write::Write(text),
        Err(error) => Osc52Write::Rejected(error),
    }
}

/// Decides whether an OSC 52 read receives an empty reply.
///
/// Reads never return clipboard contents. When `osc52_read` is disabled
/// (default) no reply is produced at all.
#[must_use]
pub fn plan_osc52_read(selection: u8, config: ClipboardConfig) -> Option<u8> {
    (config.osc52_read && is_supported_selection(selection)).then_some(selection)
}

/// Builds the explicit empty OSC 52 reply for `selection` (`c`/`p`).
#[must_use]
pub fn empty_read_reply(selection: u8) -> Option<Vec<u8>> {
    if !is_supported_selection(selection) {
        return None;
    }
    let mut reply = Vec::with_capacity(8);
    reply.extend_from_slice(b"\x1b]52;");
    reply.push(selection);
    reply.extend_from_slice(b";\x07");
    Some(reply)
}

fn is_supported_selection(selection: u8) -> bool {
    matches!(selection, b'c' | b'p')
}
