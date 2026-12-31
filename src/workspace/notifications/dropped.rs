// SPDX-License-Identifier: GPL-3.0-or-later

//! Quoted/sanitized dropped file path formatting.

/// Maximum files accepted from one drop.
pub const MAX_DROPPED_FILES: usize = 32;
/// Maximum bytes in the formatted path list.
pub const MAX_DROPPED_BYTES: usize = 8192;

/// Formats dropped paths as single-quoted shell-safe words, stripping control,
/// bidi and zero-width characters and bounding count/bytes.
#[must_use]
pub fn format_dropped_files(paths: &[String]) -> Option<String> {
    if paths.is_empty() {
        return None;
    }
    let mut out = String::new();
    for path in paths.iter().take(MAX_DROPPED_FILES) {
        let clean: String = path
            .chars()
            .filter(|ch| !ch.is_control() && !matches!(ch, '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FEFF}'))
            .take(1024)
            .collect();
        let trimmed = clean.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push('\'');
        for ch in trimmed.chars() {
            if ch == '\'' {
                out.push_str("'\\''");
            } else {
                out.push(ch);
            }
        }
        out.push('\'');
        if out.len() > MAX_DROPPED_BYTES {
            out.truncate(MAX_DROPPED_BYTES);
            break;
        }
    }
    (!out.is_empty()).then_some(out)
}
