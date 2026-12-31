// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab metadata helpers: sanitized rename, pin rules and reorder indices.

use crate::config::TabBehaviorConfig;

/// Sanitizes a manual tab title, stripping controls/bidi and capping length.
#[must_use]
pub fn sanitize_tab_title(raw: &str, max_chars: usize) -> String {
    let title: String = raw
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
        .take(max_chars.max(1))
        .collect();
    title.trim().to_owned()
}

/// Whether a tab with `pinned` state may be closed under `config`.
#[must_use]
pub fn can_close_tab(pinned: bool, config: &TabBehaviorConfig) -> bool {
    !(pinned && config.pin_blocks_close)
}

/// Toggles a tab pin state; returns the new pinned state.
#[must_use]
pub const fn toggle_pin(pinned: bool) -> bool {
    !pinned
}

/// Moves `from` to `to` in a tab list while keeping pinned tabs first when
/// `keep_first` is true. Returns the normalized target index.
#[must_use]
pub fn move_tab_index(
    from: usize,
    to: usize,
    count: usize,
    pinned: &[bool],
    keep_first: bool,
) -> Option<usize> {
    if count == 0 || from >= count || to >= count || from == to {
        return None;
    }
    let is_pinned = pinned.get(from).copied()?;
    if !keep_first {
        return Some(to);
    }
    let pinned_count = pinned.iter().take(count).filter(|value| **value).count();
    let clamped = if is_pinned {
        to.min(pinned_count.saturating_sub(1))
    } else {
        to.max(pinned_count).min(count - 1)
    };
    (clamped != from).then_some(clamped)
}

/// Returns the insertion index enforcing pinned tabs first (`pin_keep_first`).
#[must_use]
pub fn pin_index(pinned: &[bool], from: usize) -> usize {
    if pinned.get(from).copied().unwrap_or(false) {
        pinned.iter().take(from).filter(|value| **value).count()
    } else {
        pinned.iter().filter(|value| **value).count().max(from)
    }
}
