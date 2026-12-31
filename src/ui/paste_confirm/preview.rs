// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded, control-escaped paste preview text.

/// Maximum characters shown in the confirmation preview.
pub(super) const PREVIEW_CHARS: usize = 96;

pub(super) fn preview_text(text: &str) -> String {
    let mut preview = String::new();
    for (count, ch) in text.chars().enumerate() {
        if count >= PREVIEW_CHARS {
            preview.push('…');
            break;
        }
        match ch {
            '\n' => preview.push_str("\\n"),
            '\r' => preview.push_str("\\r"),
            '\t' => preview.push_str("\\t"),
            ch if ch.is_control() => {
                use std::fmt::Write as _;
                let _ = write!(preview, "\\u{{{:x}}}", u32::from(ch));
            }
            ch => preview.push(ch),
        }
    }
    preview
}
