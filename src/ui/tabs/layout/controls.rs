// SPDX-License-Identifier: GPL-3.0-or-later

//! New-tab button geometry.

use crate::panes::Rect;

pub(super) fn new_button(
    bar: Rect,
    pad_x: u32,
    pill_top: u32,
    pill_height: u32,
    enabled: bool,
) -> Option<Rect> {
    if enabled && pill_height > 0 && bar.width > pad_x.saturating_mul(2) {
        let right = bar.x.saturating_add(bar.width).saturating_sub(pad_x);
        let x = right.saturating_sub(pill_height);
        (x >= bar.x.saturating_add(pad_x)).then_some(Rect::new(
            x,
            pill_top,
            pill_height,
            pill_height,
        ))
    } else {
        None
    }
}
