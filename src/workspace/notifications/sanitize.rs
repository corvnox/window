// SPDX-License-Identifier: GPL-3.0-or-later

//! Notification text sanitization.

pub(super) fn sanitize_text(raw: &str, max: usize) -> String {
    raw.chars()
        .filter(|ch| !ch.is_control() && !matches!(ch, '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FEFF}'))
        .take(max)
        .collect::<String>()
        .trim()
        .to_owned()
}
