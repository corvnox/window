// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback viewport offsets per pane.

use std::collections::HashMap;

use corvnox_kernel::MouseMode;

use crate::error::WindowError;
use crate::panes::PaneId;

use super::{AppState, Tab};

/// Clamps a scrollback offset to the available history rows.
pub(crate) fn clamp_offset(offset: usize, max: usize) -> usize {
    offset.min(max)
}

/// Keeps a scrolled-up viewport anchored when new screen scrolls occur.
///
/// `delta_rows` is the kernel scroll delta (negative = content moved up).
/// Offsets at zero follow the live bottom and stay zero.
/// Accumulates fractional wheel lines and returns the new offset and remainder.
///
/// Overscroll at either endpoint drops the pending fraction so reversing the
/// wheel responds immediately.
pub(crate) fn accumulate_wheel(
    remainder: f64,
    delta: f64,
    offset: usize,
    max: usize,
) -> (usize, f64) {
    if max == 0 {
        return (0, 0.0);
    }
    if !delta.is_finite() {
        return (clamp_offset(offset, max), 0.0);
    }
    let remainder = if remainder.is_finite() {
        remainder
    } else {
        0.0
    };
    let total = remainder + delta;
    let whole = total.trunc();
    let mut next_remainder = total - whole;
    let mut next = if whole > 0.0 {
        offset.saturating_add(whole as usize)
    } else if whole < 0.0 {
        offset.saturating_sub((-whole) as usize)
    } else {
        offset
    };
    next = clamp_offset(next, max);
    if (next == 0 && next_remainder < 0.0) || (next == max && next_remainder > 0.0) {
        next_remainder = 0.0;
    }
    (next, next_remainder)
}

pub(crate) fn adjust_for_scroll(offset: usize, delta_rows: i32, max: usize) -> usize {
    if offset == 0 || delta_rows == 0 {
        return clamp_offset(offset, max);
    }
    let next = if delta_rows < 0 {
        offset.saturating_add(delta_rows.unsigned_abs() as usize)
    } else {
        offset.saturating_sub(delta_rows as usize)
    };
    clamp_offset(next, max)
}

/// Adjusts one pane's stored offset for a kernel scroll event.
pub(crate) fn adjust_pane_offset(
    offsets: &mut HashMap<PaneId, usize>,
    pane: PaneId,
    delta_rows: i32,
    max: usize,
) -> bool {
    let Some(current) = offsets.get(&pane).copied() else {
        return false;
    };
    let next = adjust_for_scroll(current, delta_rows, max);
    if next == current {
        return false;
    }
    if next == 0 {
        offsets.remove(&pane);
    } else {
        offsets.insert(pane, next);
    }
    true
}

impl Tab {
    /// Returns the viewport scrollbar offset for `pane` (0 = bottom).
    pub(crate) fn scroll_offset(&self, pane: PaneId) -> usize {
        self.scrollbacks.get(&pane).copied().unwrap_or(0)
    }

    /// Sets the viewport offset for `pane`; zero drops the entry.
    pub(crate) fn set_scroll_offset(&mut self, pane: PaneId, offset: usize) {
        if offset == 0 {
            self.scrollbacks.remove(&pane);
        } else {
            self.scrollbacks.insert(pane, offset);
        }
    }
}

impl AppState {
    /// Handles vertical wheel input without quantizing touchpad pixel deltas.
    ///
    /// Returns `false` when the terminal reports mouse input or is on the
    /// alternate screen, so the caller forwards the wheel to the PTY.
    pub(crate) fn scroll_viewport_delta(&mut self, delta_lines: f64) -> Result<bool, WindowError> {
        let tab = self.active_tab();
        let active = tab.layout.active();
        let session = tab.active_session()?;
        let terminal = session.pane().terminal();
        if !matches!(terminal.modes().mouse_mode(), MouseMode::Off)
            || terminal.screen().alt_active()
        {
            return Ok(false);
        }
        let max = terminal.screen().scrollback_len();
        let current = tab.scroll_offset(active);
        let remainder = tab.wheel_remainders.get(&active).copied().unwrap_or(0.0);
        let (next, remainder) = accumulate_wheel(remainder, delta_lines, current, max);
        let tab = self.active_tab_mut();
        if remainder == 0.0 {
            tab.wheel_remainders.remove(&active);
        } else {
            tab.wheel_remainders.insert(active, remainder);
        }
        if next != current {
            tab.set_scroll_offset(active, next);
            tab.clear_selection();
            tab.mark_dirty(active);
            self.dirty = true;
            self.touch_activity();
        }
        Ok(true)
    }

    /// Returns the active pane to the live bottom and marks it dirty.
    pub(crate) fn reset_active_scroll(&mut self) {
        self.cancel_scrollbar_drag();
        let tab = self.active_tab_mut();
        let active = tab.layout.active();
        tab.wheel_remainders.remove(&active);
        if tab.scroll_offset(active) != 0 {
            tab.set_scroll_offset(active, 0);
            tab.clear_selection();
            tab.mark_dirty(active);
            self.dirty = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_clamps_and_anchors_during_output() {
        assert_eq!(accumulate_wheel(0.0, 3.0, 0, 10), (3, 0.0));
        assert_eq!(accumulate_wheel(0.0, 5.0, 8, 10), (10, 0.0));
        assert_eq!(accumulate_wheel(0.0, -2.0, 4, 10), (2, 0.0));
        assert_eq!(accumulate_wheel(0.0, -5.0, 1, 10), (0, 0.0));
        assert_eq!(adjust_for_scroll(0, -5, 20), 0);
        assert_eq!(adjust_for_scroll(3, -2, 20), 5);
        assert_eq!(adjust_for_scroll(3, 1, 20), 2);
        assert_eq!(adjust_for_scroll(15, 0, 10), 10);
    }

    #[test]
    fn fractional_wheel_accumulates_and_clamps() {
        let (offset, rem) = accumulate_wheel(0.0, 0.5, 0, 10);
        assert_eq!((offset, rem), (0, 0.5));
        let (offset, rem) = accumulate_wheel(rem, 0.5, offset, 10);
        assert_eq!((offset, rem), (1, 0.0));
        let (offset, rem) = accumulate_wheel(0.25, 100.0, offset, 10);
        assert_eq!((offset, rem), (10, 0.0));
        let (offset, rem) = accumulate_wheel(0.0, -100.0, offset, 10);
        assert_eq!((offset, rem), (0, 0.0));
        assert_eq!(accumulate_wheel(0.5, 1.0, 0, 0), (0, 0.0));
        assert_eq!(accumulate_wheel(f64::NAN, f64::NAN, 3, 10), (3, 0.0));
    }

    #[test]
    fn pane_offsets_adjust_and_drop_at_zero() {
        let pane = PaneId::new(1);
        let mut offsets = HashMap::new();
        offsets.insert(pane, 2);
        assert!(adjust_pane_offset(&mut offsets, pane, -3, 10));
        assert_eq!(offsets.get(&pane), Some(&5));
        assert!(adjust_pane_offset(&mut offsets, pane, 5, 10));
        assert!(!offsets.contains_key(&pane));
        assert!(!adjust_pane_offset(&mut offsets, pane, -1, 10));
    }
}
