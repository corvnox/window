// SPDX-License-Identifier: GPL-3.0-or-later

//! Attached sidebar panel with tabs, interface and module sections.

use corvnox_skins::SkinDefinition;

use crate::panes::Rect;
use crate::ui::{Canvas, UiFont};

use super::palette::Palette;
use super::sidebar_sections::{draw_section, paint_sidebar_sections};
use super::sidebar_tabs::paint_sidebar_tabs;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_sidebar(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    bar: Rect,
    skin: &SkinDefinition,
    scale: f32,
    tab_titles: &[String],
    tab_pane_counts: &[usize],
    active: usize,
    modules: &[&'static str],
) {
    let x = bar.x as i32;
    let y = bar.y as i32;
    let w = bar.width as i32;
    let h = bar.height as i32;
    canvas.fill_rect(x, y, w, h, colors.panel);
    canvas.fill_rect(x + w - 1, y, 1, h, colors.hairline.with_alpha(140));
    let pad = (12.0 * scale).round().max(6.0) as i32;
    let row_h = (28.0 * scale).round().max(18.0) as i32;
    let left = x + pad;
    let inner_w = w - pad * 2;
    let content_w = inner_w.max(1) as u32;
    let bottom = y + h - pad;
    let mut cursor_y = y + pad;
    let gap = (8.0 * scale).round().max(4.0) as i32;
    if draw_section(
        canvas,
        small,
        "TABS",
        left,
        content_w,
        &mut cursor_y,
        bottom,
        gap,
        colors,
    ) {
        paint_sidebar_tabs(
            canvas,
            colors,
            font,
            left,
            inner_w,
            content_w,
            row_h,
            bottom,
            &mut cursor_y,
            tab_titles,
            tab_pane_counts,
            active,
            scale,
        );
        cursor_y += gap;
    }
    paint_sidebar_sections(
        canvas,
        colors,
        font,
        small,
        skin,
        left,
        content_w,
        row_h,
        bottom,
        gap,
        &mut cursor_y,
        modules,
        scale,
    );
}
