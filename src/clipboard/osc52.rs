// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC 52 clipboard policy: strict bounded base64 decoding and safe replies.

use std::fmt;

use crate::config::ClipboardConfig;

use super::MAX_CLIPBOARD_TEXT_BYTES;

/// Maximum decoded OSC 52 payload in bytes (1 MiB).
pub const MAX_OSC52_DECODED_BYTES: usize = MAX_CLIPBOARD_TEXT_BYTES;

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

/// Decodes a bounded OSC 52 base64 payload into sanitized UTF-8 text.
///
/// Invalid UTF-8 is rejected; control characters other than tab/CR/LF and
/// bidi/zero-width format characters are stripped so remote writes cannot
/// smuggle terminal escapes into the clipboard.
pub fn decode_osc52_text(payload: &[u8], max_decoded: usize) -> Result<String, Osc52Error> {
    let bytes = decode_base64(payload, max_decoded)?;
    let text = String::from_utf8(bytes).map_err(|_| Osc52Error::InvalidUtf8)?;
    Ok(sanitize_clipboard_text(&text))
}

/// Removes disallowed control and invisible formatting characters.
#[must_use]
pub fn sanitize_clipboard_text(text: &str) -> String {
    text.chars()
        .filter(|ch| is_allowed_clipboard_char(*ch))
        .collect()
}

/// Strict standard base64 decoder with a decoded-byte cap.
///
/// Accepts padded or unpadded standard base64 (`A-Z`, `a-z`, `0-9`, `+`, `/`).
/// Whitespace and URL-safe characters are rejected.
pub fn decode_base64(input: &[u8], max_decoded: usize) -> Result<Vec<u8>, Osc52Error> {
    let max_encoded = max_decoded
        .saturating_add(2)
        .checked_div(3)
        .unwrap_or(0)
        .saturating_mul(4);
    if input.len() > max_encoded {
        return Err(Osc52Error::TooLarge {
            len: input.len(),
            limit: max_encoded,
        });
    }
    let padding = input.iter().rev().take_while(|byte| **byte == b'=').count();
    if padding > 2 || (padding > 0 && !input.len().is_multiple_of(4)) {
        return Err(Osc52Error::InvalidBase64);
    }
    let Some(data) = input.get(..input.len().saturating_sub(padding)) else {
        return Err(Osc52Error::InvalidBase64);
    };
    if data.len() % 4 == 1 || data.contains(&b'=') {
        return Err(Osc52Error::InvalidBase64);
    }
    let estimate = (data.len() / 4)
        .saturating_mul(3)
        .saturating_add(match data.len() % 4 {
            2 => 1,
            3 => 2,
            _ => 0,
        })
        .min(max_decoded);
    let mut output = Vec::with_capacity(estimate);
    let mut accumulator: u32 = 0;
    let mut bits: u32 = 0;
    for &byte in data {
        let value = base64_value(byte).ok_or(Osc52Error::InvalidBase64)?;
        accumulator = (accumulator << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            if output.len() >= max_decoded {
                return Err(Osc52Error::TooLarge {
                    len: output.len().saturating_add(1),
                    limit: max_decoded,
                });
            }
            output.push(((accumulator >> bits) & 0xff) as u8);
            let mask = (1_u32 << bits).wrapping_sub(1);
            accumulator &= mask;
        }
    }
    Ok(output)
}

fn is_supported_selection(selection: u8) -> bool {
    matches!(selection, b'c' | b'p')
}

fn is_allowed_clipboard_char(ch: char) -> bool {
    if matches!(ch, '\t' | '\n' | '\r') {
        return true;
    }
    if ch.is_control() {
        return false;
    }
    !matches!(
        ch,
        '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206F}'
            | '\u{FEFF}'
    )
}

fn base64_value(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allow_all() -> ClipboardConfig {
        ClipboardConfig {
            osc52_write: true,
            osc52_read: false,
            ..ClipboardConfig::default()
        }
    }

    fn allow_read() -> ClipboardConfig {
        ClipboardConfig {
            osc52_write: false,
            osc52_read: true,
            ..ClipboardConfig::default()
        }
    }

    #[test]
    fn default_policy_denies_writes_and_reads() {
        let config = ClipboardConfig::default();
        assert_eq!(
            plan_osc52_write(b'c', b"aGVsbG8=", config),
            Osc52Write::Denied
        );
        assert_eq!(plan_osc52_read(b'c', config), None);
        assert_eq!(plan_osc52_read(b'p', config), None);
    }

    #[test]
    fn write_policy_accepts_only_clipboard_and_primary() {
        let payload = b"aGVsbG8=";
        assert_eq!(
            plan_osc52_write(b'c', payload, allow_all()),
            Osc52Write::Write("hello".to_owned())
        );
        assert_eq!(
            plan_osc52_write(b'p', payload, allow_all()),
            Osc52Write::Write("hello".to_owned())
        );
        for selection in *b"qs07X" {
            assert_eq!(
                plan_osc52_write(selection, payload, allow_all()),
                Osc52Write::Denied
            );
        }
    }

    #[test]
    fn read_reply_is_explicitly_empty_and_opt_in() {
        assert_eq!(plan_osc52_read(b'c', allow_read()), Some(b'c'));
        assert_eq!(plan_osc52_read(b'p', allow_read()), Some(b'p'));
        assert_eq!(plan_osc52_read(b'q', allow_read()), None);
        assert_eq!(
            plan_osc52_write(b'c', b"aGVsbG8=", allow_read()),
            Osc52Write::Denied
        );
        assert_eq!(empty_read_reply(b'c'), Some(b"\x1b]52;c;\x07".to_vec()));
        assert_eq!(empty_read_reply(b'p'), Some(b"\x1b]52;p;\x07".to_vec()));
        assert_eq!(empty_read_reply(b'q'), None);
    }

    #[test]
    fn base64_decodes_padded_and_unpadded_standard_alphabet() {
        assert_eq!(decode_base64(b"", 16).expect("empty"), b"");
        assert_eq!(decode_base64(b"Zg==", 16).expect("f"), b"f");
        assert_eq!(decode_base64(b"Zg", 16).expect("unpadded f"), b"f");
        assert_eq!(decode_base64(b"Zm8=", 16).expect("fo"), b"fo");
        assert_eq!(decode_base64(b"Zm8", 16).expect("unpadded fo"), b"fo");
        assert_eq!(decode_base64(b"Zm9v", 16).expect("foo"), b"foo");
        assert_eq!(decode_base64(b"Zm9vYmFy", 16).expect("foobar"), b"foobar");
        assert_eq!(
            decode_base64(b"++//", 16).expect("chars"),
            [0xfb, 0xef, 0xff]
        );
    }

    #[test]
    fn base64_rejects_malformed_input() {
        for bad in [
            &b"Z"[..],
            &b"Zg==="[..],
            &b"Z=g="[..],
            &b"Z g="[..],
            &b"Zg==\n"[..],
            &b"Zm9-"[..],
            &b"Zm9_"[..],
            &b"!z=="[..],
        ] {
            assert_eq!(
                decode_base64(bad, 16),
                Err(Osc52Error::InvalidBase64),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn base64_and_text_enforce_decoded_cap() {
        assert_eq!(MAX_OSC52_DECODED_BYTES, 1_048_576);
        assert_eq!(decode_base64(b"AAAA", 3).expect("exact"), [0, 0, 0]);
        assert_eq!(
            decode_base64(b"AAAA", 2),
            Err(Osc52Error::TooLarge { len: 3, limit: 2 })
        );
        assert_eq!(
            decode_base64(b"AAAAAAAA", 3),
            Err(Osc52Error::TooLarge { len: 8, limit: 4 })
        );
    }

    #[test]
    fn rejects_invalid_utf8_and_sanitizes_controls() {
        assert_eq!(decode_osc52_text(b"/w==", 16), Err(Osc52Error::InvalidUtf8));
        // ESC ] 0 ; spoof BEL + newline: BEL/ESC are stripped, LF is kept.
        assert_eq!(
            decode_osc52_text(b"G10wO3Nwb29mBwo=", 64).expect("decode"),
            "]0;spoof\n"
        );
        let text = sanitize_clipboard_text("a\tb\r\nc\u{1b}[31m\u{200b}d\u{feff}e\u{7f}");
        assert_eq!(text, "a\tb\r\nc[31mde");
    }

    #[test]
    fn oversized_write_is_rejected_not_truncated() {
        let encoded = vec![b'A'; (MAX_OSC52_DECODED_BYTES / 3 + 1) * 4];
        assert!(matches!(
            plan_osc52_write(b'c', &encoded, allow_all()),
            Osc52Write::Rejected(Osc52Error::TooLarge { .. })
        ));
    }
}
