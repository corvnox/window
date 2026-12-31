// SPDX-License-Identifier: GPL-3.0-or-later

//! Canvas painting for the scrollbar rail and thumb.

use crate::config::ScrollbarMode;
use crate::ui::{Canvas, Color};

use super::model::Scrollbar;

impl Scrollbar {
    /// Paints the configured rail and thumb onto the chrome canvas.
    pub fn paint(&self, canvas: &mut Canvas, background: Color, accent: Color, dragging: bool) {
        let x = self.rail_x as f32;
        let y = self.top as f32;
        let width = self.rail_width as f32;
        let height = self.height as f32;
        let radius = width / 2.0;
        let thumb_y = self.thumb_top as f32;
        let thumb_height = self.thumb_height as f32;
        if self.mode == ScrollbarMode::Line {
            let thumb = accent.with_alpha(if dragging { 255 } else { 200 });
            canvas.rounded_rect(x, thumb_y, width, thumb_height, radius, thumb);
            return;
        }
        let track = background.mix(accent, 26).with_alpha(150);
        let thumb = background
            .mix(accent, if dragging { 100 } else { 72 })
            .with_alpha(235);
        canvas.rounded_rect(x, y, width, height, radius, track);
        canvas.rounded_rect(x, thumb_y, width, thumb_height, radius, thumb);
    }
}
