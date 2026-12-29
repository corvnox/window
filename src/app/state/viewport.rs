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

/// Applies wheel scrolling (`up_lines > 0` scrolls toward older history).
pub(crate) fn scroll_by(offset: usize, up_lines: i32, max: usize) -> usize {
    let next = if up_lines >= 0 {
        offset.saturating_add(up_lines as usize)
    } else {
        offset.saturating_sub(up_lines.unsigned_abs() as usize)
    };
    clamp_offset(next, max)
}

/// Keeps a scrolled-up viewport anchored when new screen scrolls occur.
///
/// `delta_rows` is the kernel scroll delta (negative = content moved up).
/// Offsets at zero follow the live bottom and stay zero.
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
    /// Handles vertical wheel input as scrollback navigation when the active
    /// terminal is not in mouse-reporting mode and not on the alternate screen.
    ///
    /// Returns `true` when the wheel was consumed by scrollback (including
    /// when there is no history to scroll); `false` means route to the PTY.
    pub(crate) fn scroll_viewport(&mut self, up_lines: i32) -> Result<bool, WindowError> {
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
        let next = scroll_by(current, up_lines, max);
        if next != current {
            let tab = self.active_tab_mut();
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
        let tab = self.active_tab_mut();
        let active = tab.layout.active();
        if tab.scroll_offset(active) != 0 {
            tab.set_scroll_offset(active, 0);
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
        assert_eq!(scroll_by(0, 3, 10), 3);
        assert_eq!(scroll_by(8, 5, 10), 10);
        assert_eq!(scroll_by(4, -2, 10), 2);
        assert_eq!(scroll_by(1, -5, 10), 0);
        assert_eq!(adjust_for_scroll(0, -5, 20), 0);
        assert_eq!(adjust_for_scroll(3, -2, 20), 5);
        assert_eq!(adjust_for_scroll(3, 1, 20), 2);
        assert_eq!(adjust_for_scroll(15, 0, 10), 10);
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
