// SPDX-License-Identifier: GPL-3.0-or-later

//! Screen absolute-line capture for command/output ranges.

use corvnox_kernel::Screen;

/// Returns the text of absolute line `line` across scrollback and live rows.
#[must_use]
pub fn capture_absolute_line(screen: &Screen, line: usize) -> String {
    if screen.alt_active() {
        return String::new();
    }
    let limit = screen.scrollback_len();
    if line < limit {
        return screen.scrollback_row_text(line);
    }
    let row = line - limit;
    if row < screen.size().rows {
        return screen.row_text(row);
    }
    String::new()
}

/// Returns the absolute cursor line (scrollback length plus live row).
#[must_use]
pub fn cursor_absolute_line(screen: &Screen) -> usize {
    let limit = if screen.alt_active() {
        0
    } else {
        screen.scrollback_len()
    };
    limit.saturating_add(screen.cursor().row)
}

/// Joins absolute lines `start..=end` (bounded to `max_bytes`).
#[must_use]
pub fn capture_range(screen: &Screen, start: usize, end: usize, max_bytes: usize) -> String {
    let mut out = String::new();
    for line in start..=end {
        if out.len() >= max_bytes {
            break;
        }
        let text = capture_absolute_line(screen, line);
        for ch in text.trim_end().chars() {
            if out.len() >= max_bytes {
                break;
            }
            out.push(ch);
        }
        if line < end && out.len() < max_bytes {
            out.push('\n');
        }
    }
    out
}
