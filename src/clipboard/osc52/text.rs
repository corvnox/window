// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC 52 text decoding and clipboard sanitization.

use super::base64::decode_base64;
use super::error::Osc52Error;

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
