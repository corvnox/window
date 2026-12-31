// SPDX-License-Identifier: GPL-3.0-or-later

//! Sanitization and bounds for untrusted kernel text metadata.

use super::types::{MAX_HYPERLINK_CHARS, MAX_TITLE_CHARS};

/// Sanitizes a title, returning `None` when nothing printable remains.
#[must_use]
pub(crate) fn sanitize_title(raw: &str) -> Option<String> {
    let text = sanitize_text(raw, MAX_TITLE_CHARS);
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

pub(super) fn sanitize_optional(raw: &str, max_chars: usize) -> Option<String> {
    let text = sanitize_text(raw, max_chars);
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

pub(super) fn sanitize_hyperlink(raw: &str) -> Option<String> {
    let uri = sanitize_optional(raw, MAX_HYPERLINK_CHARS)?;
    let colon = uri.find(':')?;
    let scheme = uri.get(..colon)?;
    if scheme.is_empty() || scheme.len() > 16 {
        return None;
    }
    let mut bytes = scheme.bytes();
    let first = bytes.next()?;
    if !first.is_ascii_alphabetic()
        || !bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
    {
        return None;
    }
    let allowed = scheme.eq_ignore_ascii_case("http")
        || scheme.eq_ignore_ascii_case("https")
        || scheme.eq_ignore_ascii_case("mailto");
    allowed.then_some(uri)
}

fn sanitize_text(raw: &str, max_chars: usize) -> String {
    raw.chars()
        .filter(|ch| {
            !ch.is_control()
                && !matches!(
                    ch,
                    '\u{200B}'..='\u{200F}'
                        | '\u{2028}'..='\u{202E}'
                        | '\u{2060}'..='\u{2064}'
                        | '\u{2066}'..='\u{206F}'
                        | '\u{FEFF}'
                )
        })
        .take(max_chars)
        .collect()
}
