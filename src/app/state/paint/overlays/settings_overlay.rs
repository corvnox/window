// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings modal header, divider and rows orchestration.

use crate::ui::{Canvas, SettingsState, UiFont};

use super::super::palette::Palette;
use super::settings_panel::paint_settings_panel;
use super::settings_rows::paint_settings_rows;

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_settings_overlay(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    width: u32,
    height: u32,
    settings: &SettingsState,
    scale: f32,
) {
    let panel = paint_settings_panel(canvas, colors, width, height, settings, scale);
    let title_y = panel.panel_y + panel.pad + ((panel.header_h - font.height()) / 2);
    canvas.text(
        font,
        "Settings",
        panel.inner_x as i32,
        title_y as i32,
        colors.fg,
        panel.inner_w,
    );
    let divider_y = panel.panel_y + panel.pad + panel.header_h - 2;
    canvas.fill_rect(
        panel.inner_x as i32,
        divider_y as i32,
        panel.inner_w as i32,
        1,
        colors.hairline.with_alpha(140),
    );
    let rows_y = divider_y + (10.0 * scale).round().max(4.0) as u32;
    paint_settings_rows(
        canvas,
        colors,
        font,
        small,
        settings,
        panel.inner_x,
        panel.inner_w,
        rows_y,
        panel.row_h,
        panel.pad,
        panel.footer_h,
        panel.panel_y,
        panel.panel_h,
        panel.count,
        panel.visible,
        scale,
    );
}
