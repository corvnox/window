// SPDX-License-Identifier: GPL-3.0-or-later

//! Single tab pill, indicator, title and close glyph painting.

use corvnox_skins::AccentPosition;

use crate::ui::{
    Canvas, TabColorOverride, TabSlotGeometry, UiFont, indicator_metrics, paint_active_indicator,
};

use super::palette::Palette;
use super::text::{Align, center_y, draw_text};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_tab_slot(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    slot: &TabSlotGeometry,
    tab_titles: &[String],
    index: usize,
    tab_colors: &[TabColorOverride],
    base_global: TabColorOverride,
    indicator: AccentPosition,
    radius: f32,
    close_thickness: f32,
    scale: f32,
) {
    let pill = slot.pill;
    if pill.width == 0 || pill.height == 0 {
        return;
    }
    let xf = pill.x as f32;
    let yf = pill.y as f32;
    let wf = pill.width as f32;
    let hf = pill.height as f32;
    let is_active = slot.active;
    let metrics = indicator_metrics(indicator, scale);
    let overrides = tab_colors.get(index).copied().unwrap_or(base_global);
    let active_bg = overrides.active_bg.unwrap_or(colors.panel);
    let active_fg = overrides.active_fg.unwrap_or(colors.fg);
    let inactive_bg = overrides.inactive_bg.unwrap_or_else(|| {
        colors
            .recessed
            .with_alpha(if colors.light { 90 } else { 120 })
    });
    let inactive_fg = overrides.inactive_fg.unwrap_or(colors.muted);
    let accent = overrides.accent.unwrap_or(colors.accent);
    if is_active {
        canvas.shadow(
            xf,
            yf + 1.5 * scale,
            wf,
            hf,
            radius,
            5.0 * scale,
            colors
                .shadow
                .with_alpha(if colors.light { 45 } else { 110 }),
        );
        canvas.rounded_rect(xf, yf, wf, hf, radius, active_bg);
        canvas.rounded_rect_stroke(xf, yf, wf, hf, radius, 1.0, colors.hairline);
        paint_active_indicator(canvas, accent, indicator, (xf, yf, wf, hf), scale, metrics);
    } else {
        canvas.rounded_rect(xf, yf, wf, hf, radius, inactive_bg);
    }
    let text_color = if is_active { active_fg } else { inactive_fg };
    if slot.text.width > 4 && slot.text.height > 4 {
        let text_y = center_y(slot.text.y as i32, slot.text.height, font);
        draw_text(
            canvas,
            font,
            tab_titles.get(index).map_or("", String::as_str),
            slot.text.x as i32,
            text_y,
            text_color,
            slot.text.width,
            Align::Left,
        );
    }
    if let Some(close) = slot.close {
        let cx = close.x as f32 + close.width as f32 / 2.0;
        let cy = close.y as f32 + close.height as f32 / 2.0;
        let s = (close.width as f32 * 0.18).max(2.2);
        let close_color = if is_active {
            active_fg.mix(colors.muted, 35)
        } else {
            inactive_fg.with_alpha(150)
        };
        canvas.line(cx - s, cy - s, cx + s, cy + s, close_thickness, close_color);
        canvas.line(cx - s, cy + s, cx + s, cy - s, close_thickness, close_color);
    }
}
