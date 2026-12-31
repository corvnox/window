// SPDX-License-Identifier: GPL-3.0-or-later

//! Canvas painting for the context menu.

use crate::ui::{Canvas, UiFont};

use super::action::ContextMenuAction;
use super::colors::ContextMenuColors;
use super::model::ContextMenu;

impl ContextMenu {
    /// Paints the panel, hovered row and labels using `font`.
    pub fn paint(
        &self,
        canvas: &mut Canvas,
        font: &mut UiFont,
        colors: ContextMenuColors,
        scale: f64,
        hovered: Option<ContextMenuAction>,
    ) {
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let radius = (10.0 * scale).round().max(4.0) as f32;
        let panel = self.panel;
        let (x, y, w, h) = (
            panel.x as f32,
            panel.y as f32,
            panel.width as f32,
            panel.height as f32,
        );
        canvas.shadow(
            x,
            y + (6.0 * scale) as f32,
            w,
            h,
            radius,
            (18.0 * scale).round().max(6.0) as f32,
            colors.shadow.with_alpha(180),
        );
        canvas.rounded_rect(x, y, w, h, radius, colors.panel);
        canvas.rounded_rect_stroke(
            x,
            y,
            w,
            h,
            radius,
            (1.0 * scale).max(1.0) as f32,
            colors.border.with_alpha(150),
        );
        let row_radius = (6.0 * scale).round().max(3.0) as f32;
        for (item, label) in self.items.iter().zip(self.labels.iter()) {
            let hovered_row = hovered == Some(item.action) && self.enabled(item.action);
            if hovered_row {
                canvas.rounded_rect(
                    item.rect.x as f32,
                    item.rect.y as f32,
                    item.rect.width as f32,
                    item.rect.height as f32,
                    row_radius,
                    colors.panel.mix(colors.accent, 18),
                );
            }
            let color = if self.enabled(item.action) {
                if hovered_row {
                    colors.foreground.mix(colors.accent, 18)
                } else {
                    colors.foreground
                }
            } else {
                colors.muted
            };
            let text_x = item.rect.x.saturating_add(self.pad_x) as i32;
            let text_y = item.rect.y
                + item
                    .rect
                    .height
                    .saturating_sub(font.height())
                    .saturating_div(2);
            let max_width = item.rect.width.saturating_sub(self.pad_x.saturating_mul(2));
            canvas.text(font, label, text_x, text_y as i32, color, max_width);
        }
    }
}
