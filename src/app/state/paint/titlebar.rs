// SPDX-License-Identifier: GPL-3.0-or-later

//! Titlebar strip, control hover loop and centered title painting.

use corvnox_skins::SkinDefinition;

use crate::ui::{Canvas, TitlebarButton, TitlebarGeometry, UiFont};

use super::palette::Palette;
use super::text::{Align, center_y, draw_text};
use super::titlebar_controls::paint_titlebar_controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_titlebar(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    geometry: TitlebarGeometry,
    skin: &SkinDefinition,
    scale: f32,
    title: &str,
    hover: Option<TitlebarButton>,
) {
    let rect = geometry.rect();
    let x = rect.x as i32;
    let y = rect.y as i32;
    let w = rect.width as i32;
    let h = rect.height as i32;
    canvas.fill_rect(x, y, w, h, colors.chrome_bg);
    canvas.fill_rect(x, y + h - 1, w, 1, colors.hairline.with_alpha(110));
    let spec = skin.titlebar;
    paint_titlebar_controls(canvas, colors, geometry, skin, scale, hover);
    if spec.show_title {
        let title_rect = geometry.title_rect();
        let pad = (12.0 * scale).max(6.0) as u32;
        if title_rect.width > pad * 2 {
            let text_y = center_y(title_rect.y as i32, title_rect.height, font);
            let max_w = title_rect.width - pad * 2;
            let align = if spec.controls.title_centered {
                Align::Center
            } else {
                Align::Left
            };
            draw_text(
                canvas,
                font,
                title,
                title_rect.x as i32 + pad as i32,
                text_y,
                colors.fg.with_alpha(235),
                max_w,
                align,
            );
        }
    }
}
