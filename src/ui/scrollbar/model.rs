// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollbar geometry state.

use crate::config::ScrollbarMode;

pub(super) const CORNER_INSET_LOGICAL: f64 = 6.0;
pub(super) const TRACK_INSET_LOGICAL: f64 = 2.0;
pub(super) const LINE_HIT_LOGICAL: f64 = 10.0;

/// Scrollbar geometry for one pane viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Scrollbar {
    pub(super) mode: ScrollbarMode,
    pub(super) x: u32,
    pub(super) top: u32,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) rail_x: u32,
    pub(super) rail_width: u32,
    pub(super) thumb_top: u32,
    pub(super) thumb_height: u32,
    pub(super) limit: usize,
    pub(super) offset: usize,
}
