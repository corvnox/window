// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-tab slot geometry inside the strip.

use corvnox_skins::TabSlot;

use crate::panes::Rect;

use super::super::geometry::TabSlotGeometry;

pub(super) struct SlotContext {
    pub(super) bar_x: u32,
    pub(super) bar_y: u32,
    pub(super) bar_height: u32,
    pub(super) pad_x: u32,
    pub(super) pill_top: u32,
    pub(super) pill_height: u32,
    pub(super) text_area_top: u32,
    pub(super) text_area_height: u32,
    pub(super) base_pad: u32,
    pub(super) dot_space: u32,
    pub(super) close_size: u32,
    pub(super) close_margin: u32,
    pub(super) close_gap: u32,
    pub(super) right_pad: u32,
    pub(super) close_threshold: u32,
    pub(super) show_close: bool,
}

pub(super) fn build_slot(slot: TabSlot, usable: u32, ctx: &SlotContext) -> TabSlotGeometry {
    let visible = slot.width > 0 && slot.x < usable;
    let slot_width = if visible {
        slot.width.min(usable.saturating_sub(slot.x))
    } else {
        0
    };
    let tx = ctx.bar_x.saturating_add(ctx.pad_x).saturating_add(slot.x);
    if slot_width == 0 {
        return TabSlotGeometry {
            active: slot.active,
            ..TabSlotGeometry::default()
        };
    }
    let slot_rect = Rect::new(tx, ctx.bar_y, slot_width, ctx.bar_height);
    let pill = Rect::new(tx, ctx.pill_top, slot_width, ctx.pill_height);
    let close = if ctx.show_close && slot_width > ctx.close_threshold {
        let x = tx
            .saturating_add(slot_width)
            .saturating_sub(ctx.close_margin)
            .saturating_sub(ctx.close_size);
        let y = ctx
            .pill_top
            .saturating_add(ctx.pill_height.saturating_sub(ctx.close_size) / 2);
        Some(Rect::new(x, y, ctx.close_size, ctx.close_size))
    } else {
        None
    };
    let text_x = tx
        .saturating_add(ctx.base_pad)
        .saturating_add(ctx.dot_space);
    let text_right = close.map_or(
        tx.saturating_add(slot_width).saturating_sub(ctx.right_pad),
        |rect| rect.x.saturating_sub(ctx.close_gap),
    );
    let text_width = text_right.saturating_sub(text_x);
    TabSlotGeometry {
        slot: slot_rect,
        pill,
        text: Rect::new(text_x, ctx.text_area_top, text_width, ctx.text_area_height),
        close,
        active: slot.active,
    }
}
