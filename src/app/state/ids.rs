// SPDX-License-Identifier: GPL-3.0-or-later

//! Stable presentation view ids shared by panes and the chrome canvas.

use crate::gpu::ViewId;
use crate::panes::PaneId;

pub(super) const VIEW_WINDOW_BG: u64 = 0x0080_0000_0000_0000;
pub(super) const VIEW_CHROME_CANVAS: u64 = 0x0090_0000_0000_0000;
pub(super) const VIEW_PANE_SURFACE_BASE: u64 = 0x0100_0000_0000_0000;

pub(super) fn pane_surface_view_id(tab_id: u64, id: PaneId) -> ViewId {
    let tab_bits = (tab_id & 0x00FF_FFFF) << 32;
    let pane_bits = id.get() & 0xFFFF_FFFF;
    ViewId::new(VIEW_PANE_SURFACE_BASE | tab_bits | pane_bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_ids_are_unique_per_tab_pane_and_kind() {
        let ids = [
            ViewId::new(VIEW_WINDOW_BG),
            ViewId::new(VIEW_CHROME_CANVAS),
            pane_surface_view_id(1, PaneId::new(1)),
            pane_surface_view_id(1, PaneId::new(2)),
            pane_surface_view_id(2, PaneId::new(1)),
        ];
        for (index, id) in ids.iter().enumerate() {
            assert!(!ids[..index].contains(id), "duplicate view id {id:?}");
        }
    }
}
