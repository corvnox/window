// SPDX-License-Identifier: GPL-3.0-or-later

//! Export text sanitization and screen collection.

use corvnox_kernel::Screen;

use crate::workspace::blocks::capture_absolute_line;

/// Sanitizes exported text (keeps `\n`/`\t`, strips controls/bidi/zero-width)
/// and caps output to at most `max_bytes` at a UTF-8 boundary.
#[must_use]
pub fn sanitize_export(text: &str, max_bytes: usize) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        let allowed = ch == '\n' || ch == '\t' || (!ch.is_control() && !is_hidden(ch));
        if !allowed {
            continue;
        }
        if out.len() + ch.len_utf8() > max_bytes {
            break;
        }
        out.push(ch);
    }
    out
}

/// Collects bounded sanitized scrollback + live screen text from `screen`.
#[must_use]
pub fn screen_text(screen: &Screen, max_bytes: usize) -> String {
    if screen.alt_active() {
        return String::new();
    }
    let limit = screen.scrollback_len();
    let rows = screen.size().rows;
    let mut raw = String::new();
    for line in 0..limit.saturating_add(rows) {
        if raw.len() > max_bytes.saturating_mul(2) {
            break;
        }
        raw.push_str(&capture_absolute_line(screen, line));
        raw.push('\n');
    }
    sanitize_export(&raw, max_bytes)
}

fn is_hidden(ch: char) -> bool {
    matches!(
        ch,
        '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
    )
}
