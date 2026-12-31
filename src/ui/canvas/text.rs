// SPDX-License-Identifier: GPL-3.0-or-later

//! Anti-aliased text drawing through the UI font.

use crate::ui::font::UiFont;

use super::color::Color;
use super::surface::Canvas;

impl Canvas {
    /// Draws anti-aliased UI text with the system font, clipped to `max_width`.
    ///
    /// Returns the drawn advance width in pixels.
    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &mut self,
        font: &mut UiFont,
        text: &str,
        x: i32,
        y_top: i32,
        color: Color,
        max_width: u32,
    ) -> u32 {
        font.draw(self, text, x, y_top, color, max_width)
    }
}
