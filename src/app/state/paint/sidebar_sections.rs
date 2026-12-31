// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar section headings, interface row and modules list painting.

use corvnox_skins::SkinDefinition;

use crate::ui::{Canvas, UiFont};

use super::palette::Palette;
use super::sidebar_modules::paint_sidebar_modules;
use super::text::center_y;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_sidebar_sections(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    skin: &SkinDefinition,
    left: i32,
    content_w: u32,
    row_h: i32,
    bottom: i32,
    gap: i32,
    cursor_y: &mut i32,
    modules: &[&'static str],
    scale: f32,
) {
    if draw_section(
        canvas,
        small,
        "INTERFACE",
        left,
        content_w,
        cursor_y,
        bottom,
        gap,
        colors,
    ) && *cursor_y + row_h <= bottom
    {
        let text_y = center_y(*cursor_y, row_h as u32, font);
        canvas.text(font, &skin.label, left, text_y, colors.fg, content_w);
        *cursor_y += row_h + gap;
    }
    if draw_section(
        canvas, small, "MODULES", left, content_w, cursor_y, bottom, gap, colors,
    ) {
        paint_sidebar_modules(
            canvas, colors, font, left, content_w, row_h, bottom, cursor_y, modules, scale,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_section(
    canvas: &mut Canvas,
    small: &mut UiFont,
    label: &str,
    left: i32,
    content_w: u32,
    cursor_y: &mut i32,
    bottom: i32,
    gap: i32,
    colors: &Palette,
) -> bool {
    if *cursor_y + small.height() as i32 > bottom {
        return false;
    }
    canvas.text(small, label, left, *cursor_y, colors.muted, content_w);
    *cursor_y += small.height() as i32 + gap;
    true
}
