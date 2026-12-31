// SPDX-License-Identifier: GPL-3.0-or-later

//! Dropdown menu panel, item labels and shortcuts painting.

use crate::ui::{Canvas, DropdownLayout, UiFont};

use super::palette::Palette;
use super::text::{Align, center_y, draw_text};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_dropdown(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    layout: &DropdownLayout,
    cursor: winit::dpi::PhysicalPosition<f64>,
    scale: f32,
) {
    let panel = layout.panel;
    if panel.width == 0 || panel.height == 0 {
        return;
    }
    let radius = (10.0 * scale).max(6.0);
    canvas.shadow(
        panel.x as f32,
        panel.y as f32 + 6.0 * scale,
        panel.width as f32,
        panel.height as f32,
        radius,
        18.0 * scale,
        colors.shadow.with_alpha(180),
    );
    canvas.rounded_rect(
        panel.x as f32,
        panel.y as f32,
        panel.width as f32,
        panel.height as f32,
        radius,
        colors.panel,
    );
    canvas.rounded_rect_stroke(
        panel.x as f32,
        panel.y as f32,
        panel.width as f32,
        panel.height as f32,
        radius,
        1.0,
        colors.hairline,
    );
    let pad = (8.0 * scale).round().max(4.0) as i32;
    for item in &layout.items {
        let rect = item.rect;
        let hovered = rect.contains_point(cursor.x, cursor.y);
        if hovered {
            canvas.rounded_rect(
                rect.x as f32 - 2.0 * scale,
                rect.y as f32 + 2.0 * scale,
                (rect.width as f32 + 4.0 * scale).max(1.0),
                (rect.height as f32 - 4.0 * scale).max(1.0),
                (6.0 * scale).max(3.0),
                colors.select,
            );
        }
        let text_y = center_y(rect.y as i32, rect.height, font);
        let shortcut_w = small.measure(item.entry.shortcut);
        let max_w = rect.width.max(1);
        let label_w = max_w.saturating_sub(shortcut_w.saturating_add(pad as u32 * 2));
        draw_text(
            canvas,
            font,
            item.entry.label,
            rect.x as i32 + pad,
            text_y,
            if hovered {
                colors.fg
            } else {
                colors.fg.mix(colors.muted, 20)
            },
            label_w.max(1),
            Align::Left,
        );
        if shortcut_w > 0 {
            let sy = center_y(rect.y as i32, rect.height, small);
            draw_text(
                canvas,
                small,
                item.entry.shortcut,
                rect.x as i32 + pad,
                sy,
                colors.muted,
                max_w.saturating_sub(pad as u32 * 2),
                Align::Right,
            );
        }
    }
}
