// SPDX-License-Identifier: GPL-3.0-or-later

//! Link URI sanitization and scheme syntax validation.

// SPDX-License-Identifier: GPL-3.0-or-later

//! Link URI sanitization, scheme allowlist and hover state.

/// Maximum URI characters retained/stored.
pub const MAX_LINK_URI_CHARS: usize = 1024;

/// Sanitizes an untrusted URI and validates its scheme syntax.
#[must_use]
pub fn sanitize_link_uri(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .chars()
        .filter(|ch| {
            !ch.is_control()
                && !matches!(
                    ch,
                    '\u{200B}'..='\u{200F}'
                        | '\u{2028}'..='\u{202E}'
                        | '\u{2060}'..='\u{206F}'
                        | '\u{FEFF}'
                )
        })
        .take(MAX_LINK_URI_CHARS)
        .collect();
    let uri = cleaned.trim();
    let colon = uri.find(':')?;
    let scheme = uri.get(..colon)?;
    let mut chars = scheme.chars();
    let first = chars.next()?;
    let valid = !scheme.is_empty()
        && scheme.len() <= 16
        && first.is_ascii_alphabetic()
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '-' | '.'));
    valid.then(|| uri.to_owned())
}
