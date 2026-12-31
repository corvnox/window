// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded notification/bell center overlay painting.

use crate::app::state::notify_paint::panel::paint_panel;
use crate::app::state::paint::{Align, Palette, center_y, draw_text};
use crate::ui::{Canvas, UiFont};
use crate::workspace::notifications::NotificationCenter;

const VISIBLE_ROWS: usize = 8;
const ROW_HEIGHT: f32 = 26.0;

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_notifications_overlay(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    width: u32,
    height: u32,
    center: &NotificationCenter,
    scale: f32,
) {
    let rows = center.len().clamp(1, VISIBLE_ROWS);
    let body_h = rows as f32 * ROW_HEIGHT;
    let panel = paint_panel(canvas, colors, width, height, scale, 460.0, body_h);
    let top = panel.panel_y + panel.pad;
    draw_text(
        canvas,
        font,
        "Notifications",
        panel.inner_x as i32,
        center_y(top as i32, panel.header_h, font),
        colors.accent,
        panel.inner_w,
        Align::Left,
    );
    let entries: Vec<_> = center.entries().iter().rev().take(VISIBLE_ROWS).collect();
    let mut y = top + panel.header_h;
    let row_h = (ROW_HEIGHT * scale).round().max(16.0) as u32;
    for entry in entries {
        let label = format!("[{}] {}", entry.tab_id, entry.text);
        draw_text(
            canvas,
            small,
            &label,
            panel.inner_x as i32,
            center_y(y as i32, row_h, small),
            colors.fg,
            panel.inner_w,
            Align::Left,
        );
        y = y.saturating_add(row_h);
    }
    let footer_y = panel.panel_y + panel.panel_h - panel.pad - panel.footer_h;
    draw_text(
        canvas,
        small,
        "Esc / Enter close",
        panel.inner_x as i32,
        center_y(footer_y as i32, panel.footer_h, small),
        colors.muted,
        panel.inner_w,
        Align::Center,
    );
}
