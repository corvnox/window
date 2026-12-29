// SPDX-License-Identifier: GPL-3.0-or-later

//! Unsafe-paste confirmation modal painting.
//!
//! Draws a compact panel over a dimmed backdrop using the same [`Canvas`] and
//! [`UiFont`] chrome style as the palette and settings modals.

use crate::ui::{Canvas, Color, PasteConfirmState, UiFont};

use super::paint::{Align, Palette, center_y, draw_text};

/// Paints the unsafe-paste confirmation modal over the current frame.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_paste_overlay(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    width: u32,
    height: u32,
    paste: &PasteConfirmState,
    scale: f32,
) {
    canvas.fill_rect(
        0,
        0,
        width as i32,
        height as i32,
        Color::rgba(0, 0, 0, if colors.light { 80 } else { 120 }),
    );
    let margin = (28.0 * scale).round().max(16.0) as u32;
    let pad = (14.0 * scale).round().max(8.0) as u32;
    let header_h = (40.0 * scale).round().max(28.0) as u32;
    let preview_h = (44.0 * scale).round().max(32.0) as u32;
    let footer_h = (28.0 * scale).round().max(20.0) as u32;
    let panel_w = ((560.0 * scale).round() as u32)
        .min(width.saturating_sub(margin * 2))
        .max(220);
    let content_h = pad
        .saturating_add(header_h)
        .saturating_add(preview_h)
        .saturating_add(pad)
        .saturating_add(footer_h)
        .saturating_add(pad);
    let panel_h = content_h.min(height.saturating_sub(margin * 2).max(120));
    let panel_x = width.saturating_sub(panel_w) / 2;
    let panel_y = height.saturating_sub(panel_h) / 2;
    let radius = (14.0 * scale).max(8.0);
    canvas.shadow(
        panel_x as f32,
        panel_y as f32 + 8.0 * scale,
        panel_w as f32,
        panel_h as f32,
        radius,
        26.0 * scale,
        colors.shadow.with_alpha(190),
    );
    canvas.rounded_rect(
        panel_x as f32,
        panel_y as f32,
        panel_w as f32,
        panel_h as f32,
        radius,
        colors.panel,
    );
    canvas.rounded_rect_stroke(
        panel_x as f32,
        panel_y as f32,
        panel_w as f32,
        panel_h as f32,
        radius,
        1.0,
        colors.hairline,
    );
    let inner_x = panel_x + pad;
    let inner_w = panel_w.saturating_sub(pad * 2);
    let qpad = (12.0 * scale).round().max(6.0) as i32;
    let title_y = center_y(panel_y as i32 + pad as i32, header_h, font);
    draw_text(
        canvas,
        font,
        "Paste protection",
        inner_x as i32,
        title_y,
        colors.accent,
        inner_w,
        Align::Left,
    );
    let risk_line = paste
        .risk()
        .map(|risk| {
            let reasons = risk.reasons();
            if reasons.is_empty() {
                format!("{} bytes", risk.bytes)
            } else {
                format!("{} • {} bytes", reasons.join(", "), risk.bytes)
            }
        })
        .unwrap_or_else(|| "unsafe clipboard text".to_owned());
    let risk_y = center_y(
        panel_y as i32 + pad as i32 + header_h as i32,
        preview_h.saturating_sub(preview_h / 2),
        small,
    );
    draw_text(
        canvas,
        small,
        &risk_line,
        inner_x as i32 + qpad,
        risk_y,
        colors.muted,
        inner_w.saturating_sub(qpad as u32 * 2),
        Align::Left,
    );
    let preview_top = panel_y + pad + header_h;
    canvas.rounded_rect(
        inner_x as f32,
        preview_top as f32,
        inner_w as f32,
        preview_h as f32,
        (8.0 * scale).max(5.0),
        colors.recessed,
    );
    let preview_text = if paste.preview().is_empty() {
        "(empty)"
    } else {
        paste.preview()
    };
    draw_text(
        canvas,
        small,
        preview_text,
        inner_x as i32 + qpad,
        center_y(preview_top as i32 + qpad / 2, preview_h, small),
        colors.fg,
        inner_w.saturating_sub(qpad as u32 * 2),
        Align::Left,
    );
    let hint = "Enter / Y paste    Esc / N cancel";
    let footer_y = preview_top + preview_h + pad;
    draw_text(
        canvas,
        small,
        hint,
        inner_x as i32,
        center_y(footer_y as i32, footer_h, small),
        colors.muted,
        inner_w,
        Align::Center,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clipboard::PasteRisk;
    use crate::config::ThemeConfig;
    use crate::ui::UiTheme;

    use super::super::paint::theme_palette;

    #[test]
    fn paints_confirm_modal_on_normal_and_tiny_canvases() {
        let colors = theme_palette(UiTheme::from_config(&ThemeConfig::default()));
        let mut font = UiFont::system(13.0, 1.0);
        let mut small = UiFont::system(11.0, 1.0);
        let mut paste = PasteConfirmState::default();
        let risk = PasteRisk::assess("a\nb");
        paste.open("a\nb".to_owned(), risk);
        let mut canvas = Canvas::new(640, 360);
        paint_paste_overlay(
            &mut canvas,
            &colors,
            &mut font,
            &mut small,
            640,
            360,
            &paste,
            1.0,
        );
        assert_eq!(canvas.width(), 640);
        let mut tiny = Canvas::new(32, 24);
        paint_paste_overlay(
            &mut tiny, &colors, &mut font, &mut small, 32, 24, &paste, 1.0,
        );
        assert_eq!(tiny.width(), 32);
    }
}
