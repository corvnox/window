// SPDX-License-Identifier: GPL-3.0-or-later

//! Sanitization helpers for untrusted command/output text.

/// Strips controls, bidi and zero-width characters and caps character count.
pub(super) fn sanitize_block_text(raw: &str, max_chars: usize) -> String {
    raw.chars()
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
        .take(max_chars)
        .collect::<String>()
        .trim()
        .to_owned()
}
