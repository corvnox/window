// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel scroll anchoring and per-pane offset adjustment.

use std::collections::HashMap;

use crate::panes::PaneId;

use super::wheel::clamp_offset;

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
