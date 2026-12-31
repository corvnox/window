// SPDX-License-Identifier: GPL-3.0-or-later

//! Legacy right-aligned titlebar geometry.

use super::super::buttons::TitlebarButton;
use super::state::TitlebarGeometry;
use crate::panes::Rect;

impl TitlebarGeometry {
    /// Builds legacy right-aligned glyph geometry for a window width and
    /// physical titlebar height (kept for compatibility and tests).
    ///
    /// Returns `None` when the titlebar is hidden (zero height/width).
    #[must_use]
    pub fn new(window_width: u32, titlebar_height: u32) -> Option<Self> {
        if window_width == 0 || titlebar_height == 0 {
            return None;
        }
        let button_width = titlebar_height.min(window_width / 3).max(1);
        let button_rect = |button: TitlebarButton| {
            let from_right: u32 = match button {
                TitlebarButton::Close => 0,
                TitlebarButton::Maximize => 1,
                TitlebarButton::Minimize => 2,
            };
            let right = window_width.saturating_sub(from_right.saturating_mul(button_width));
            let x = right.saturating_sub(button_width);
            Rect::new(x, 0, right.saturating_sub(x), titlebar_height)
        };
        let buttons = TitlebarButton::ALL.map(|button| (button, button_rect(button)));
        let buttons_width = button_width
            .saturating_mul(TitlebarButton::ALL.len() as u32)
            .min(window_width);
        let title = Rect::new(
            0,
            0,
            window_width.saturating_sub(buttons_width),
            titlebar_height,
        );
        Some(Self {
            rect: Rect::new(0, 0, window_width, titlebar_height),
            buttons,
            title,
            drag: title,
        })
    }
}
