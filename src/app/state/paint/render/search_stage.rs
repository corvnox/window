// SPDX-License-Identifier: GPL-3.0-or-later

//! Inline history search panel painting stage.

use crate::app::state::AppState;
use crate::ui::Canvas;

use super::super::palette::Palette;
use super::super::text::{Align, center_y, draw_text};

impl AppState {
    pub(super) fn paint_search_stage(&mut self, canvas: &mut Canvas, colors: &Palette) {
        if let Some(search) = &self.history_search
            && let Some(layout) = self.search_layout()
        {
            let panel = layout.panel;
            canvas.fill_rect(
                panel.x as i32,
                panel.y as i32,
                panel.width as i32,
                panel.height as i32,
                colors.panel,
            );
            let info = format!("Find: {}", search.query());
            let status = search.status();
            let status_width = self
                .ui_small
                .measure(&status)
                .saturating_add(8)
                .min(panel.width / 2);
            let y = center_y(panel.y as i32, layout.input_height, &self.ui_small);
            let _ = draw_text(
                canvas,
                &mut self.ui_small,
                &info,
                panel.x as i32 + 4,
                y,
                colors.fg,
                panel.width.saturating_sub(status_width + 8),
                Align::Left,
            );
            let _ = draw_text(
                canvas,
                &mut self.ui_small,
                &status,
                panel.x.saturating_add(panel.width - status_width) as i32,
                y,
                colors.muted,
                status_width.saturating_sub(4),
                Align::Right,
            );
            let options = search.options();
            let case = if options.case_sensitive {
                "Case: on"
            } else {
                "Case: off"
            };
            let word = if options.whole_word {
                "Word: on"
            } else {
                "Word: off"
            };
            let buttons = [
                ("Prev", false),
                ("Next", false),
                ("Close", false),
                (case, options.case_sensitive),
                (word, options.whole_word),
            ];
            for (rect, (label, active)) in layout.buttons.iter().zip(buttons) {
                canvas.fill_rect(
                    rect.x as i32,
                    rect.y as i32,
                    rect.width as i32,
                    rect.height as i32,
                    if active {
                        colors.select
                    } else {
                        colors.recessed
                    },
                );
                let y = center_y(rect.y as i32, rect.height, &self.ui_small);
                let _ = draw_text(
                    canvas,
                    &mut self.ui_small,
                    label,
                    rect.x as i32,
                    y,
                    colors.fg,
                    rect.width,
                    Align::Center,
                );
            }
        }
    }
}
