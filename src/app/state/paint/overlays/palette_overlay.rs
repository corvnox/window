// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette modal search slot and result rows orchestration.

use crate::ui::{Canvas, PaletteState, UiFont};

use super::super::palette::Palette;
use super::palette_panel::paint_palette_panel;
use super::palette_rows::paint_palette_rows;
use super::palette_search::paint_palette_search;

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_palette_overlay(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    width: u32,
    height: u32,
    palette: &PaletteState,
    scale: f32,
) {
    let panel = paint_palette_panel(canvas, colors, width, height, palette, scale);
    paint_palette_search(
        canvas,
        colors,
        font,
        palette,
        panel.inner_x,
        panel.inner_w,
        panel.search_y,
        panel.search_h,
        scale,
    );
    paint_palette_rows(
        canvas,
        colors,
        font,
        small,
        panel.inner_x,
        panel.inner_w,
        panel.rows_y,
        panel.row_h,
        panel.pad,
        panel.search_h,
        panel.panel_h,
        scale,
        palette,
    );
}
