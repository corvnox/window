// SPDX-License-Identifier: GPL-3.0-or-later

//! Stable presentation view ids shared by panes and the chrome canvas.

use crate::gpu::ViewId;
use crate::panes::PaneId;

pub(super) const VIEW_WINDOW_BG: u64 = 0x0080_0000_0000_0000;
pub(super) const VIEW_CHROME_CANVAS: u64 = 0x0090_0000_0000_0000;
pub(super) const VIEW_PANE_SURFACE_BASE: u64 = 0x0400_0000_0000_0000;

pub(super) fn pane_surface_view_id(id: PaneId) -> ViewId {
    ViewId::new(VIEW_PANE_SURFACE_BASE.wrapping_add(id.get()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_ids_are_unique_per_element_kind() {
        let ids = [
            ViewId::new(VIEW_WINDOW_BG),
            ViewId::new(VIEW_CHROME_CANVAS),
            pane_surface_view_id(PaneId::new(1)),
            pane_surface_view_id(PaneId::new(2)),
        ];
        for (index, id) in ids.iter().enumerate() {
            assert!(!ids[..index].contains(id), "duplicate view id {id:?}");
        }
    }
}
