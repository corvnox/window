// SPDX-License-Identifier: GPL-3.0-or-later

//! Search panel geometry and button hit testing.

use crate::panes::Rect;

#[derive(Clone, Copy)]
pub(crate) struct SearchLayout {
    pub(crate) panel: Rect,
    pub(crate) buttons: [Rect; 5],
    pub(crate) input_height: u32,
}

impl SearchLayout {
    pub(crate) fn new(pane: Rect, scale: f64) -> Option<Self> {
        let scale = scale.clamp(1.0, 4.0);
        let width = pane.width.min((420.0 * scale).round() as u32);
        let height = pane.height.min((104.0 * scale).round() as u32);
        if width < 3 || height < 3 {
            return None;
        }
        let x = pane.x.saturating_add(pane.width - width);
        let y = pane.y;
        let panel = Rect::new(x, y, width, height);
        let input_height = height / 3;
        let button_y = y.saturating_add(input_height);
        let button_height = height / 3;
        let option_y = button_y.saturating_add(button_height);
        let option_height = height - input_height - button_height;
        let third = width / 3;
        let half = width / 2;
        let buttons = [
            Rect::new(x, button_y, third, button_height),
            Rect::new(x.saturating_add(third), button_y, third, button_height),
            Rect::new(
                x.saturating_add(third * 2),
                button_y,
                width - third * 2,
                button_height,
            ),
            Rect::new(x, option_y, half, option_height),
            Rect::new(
                x.saturating_add(half),
                option_y,
                width - half,
                option_height,
            ),
        ];
        Some(Self {
            panel,
            buttons,
            input_height,
        })
    }

    pub(crate) fn hit(self, x: f64, y: f64) -> Option<usize> {
        self.buttons
            .iter()
            .position(|rect| rect.contains_point(x, y))
    }
}
