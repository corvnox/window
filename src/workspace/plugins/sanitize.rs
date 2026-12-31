// SPDX-License-Identifier: GPL-3.0-or-later

//! Plugin id and label sanitization.

pub(super) fn sanitize_id(raw: &str, max: usize) -> String {
    raw.chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
        .take(max)
        .collect()
}

pub(super) fn sanitize_label(raw: &str, max: usize) -> String {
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
        .take(max)
        .collect::<String>()
        .trim()
        .to_owned()
}
