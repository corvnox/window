// SPDX-License-Identifier: GPL-3.0-or-later

//! Menu bar strip and heading label painting.

use crate::ui::MenuGroup;

use crate::panes::Rect;
use crate::ui::{Canvas, HeadingLayout, UiFont};

use super::palette::Palette;
use super::text::{Align, center_y, draw_text};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_menu_bar(
    canvas: &mut Canvas,
    colors: &Palette,
    small: &mut UiFont,
    groups: &[&MenuGroup],
    headings: &[HeadingLayout],
    open_index: Option<usize>,
    cursor: winit::dpi::PhysicalPosition<f64>,
    scale: f32,
) {
    let bar = headings.first().map_or_else(
        || Rect::new(0, 0, canvas.width(), 0),
        |heading| Rect::new(0, heading.rect.y, canvas.width(), heading.rect.height),
    );
    let x = bar.x as i32;
    let y = bar.y as i32;
    let w = bar.width as i32;
    let h = bar.height as i32;
    if h == 0 {
        return;
    }
    canvas.fill_rect(x, y, w, h, colors.chrome_bg.mix(colors.recessed, 12));
    canvas.fill_rect(x, y + h - 1, w, 1, colors.hairline.with_alpha(120));
    let text_y = center_y(y, bar.height, small);
    for heading in headings {
        let Some(group) = groups.get(heading.index) else {
            continue;
        };
        let rect = heading.rect;
        let active = open_index == Some(heading.index);
        let hovered = rect.contains_point(cursor.x, cursor.y) && open_index.is_some();
        if active || hovered {
            canvas.rounded_rect(
                rect.x as f32 + scale,
                rect.y as f32 + (3.0 * scale),
                (rect.width as f32 - 2.0 * scale).max(1.0),
                (rect.height as f32 - 6.0 * scale).max(1.0),
                (6.0 * scale).max(3.0),
                colors.select,
            );
        }
        let color = if active || hovered {
            colors.fg
        } else {
            colors.fg.mix(colors.muted, 22)
        };
        let pad = (10.0 * scale).max(6.0) as u32;
        if rect.width > pad * 2 {
            draw_text(
                canvas,
                small,
                group.title,
                rect.x as i32 + pad as i32,
                text_y,
                color,
                rect.width - pad * 2,
                Align::Center,
            );
        }
    }
}
