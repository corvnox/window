// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::ScrollbarMode;
use crate::panes::Rect;
use crate::ui::{Canvas, Color};

use super::super::Scrollbar;
use super::fixtures::config;

#[test]
fn paint_draws_inside_pane_gutter_only() {
    for (mode, expect_track) in [(ScrollbarMode::Line, false), (ScrollbarMode::Bar, true)] {
        let bar = Scrollbar::new(Rect::new(100, 50, 480, 300), 24, 100, 0, 1.0, &config(mode))
            .expect("bar");
        let mut canvas = Canvas::new(640, 400);
        bar.paint(
            &mut canvas,
            Color::rgb(21, 21, 33),
            Color::rgb(196, 167, 231),
            false,
        );
        assert_eq!(canvas.pixel(0, 0), Some(Color::TRANSPARENT));
        assert_eq!(
            canvas.pixel(bar.rail_x - 1, bar.top),
            Some(Color::TRANSPARENT)
        );
        assert_ne!(
            canvas.pixel(bar.rail_x + bar.rail_width / 2, bar.thumb_top),
            Some(Color::TRANSPARENT)
        );
        if expect_track {
            assert_ne!(
                canvas.pixel(bar.rail_x + bar.rail_width / 2, bar.top),
                Some(Color::TRANSPARENT)
            );
        } else {
            assert_eq!(
                canvas.pixel(bar.rail_x + bar.rail_width / 2, bar.top),
                Some(Color::TRANSPARENT)
            );
        }
    }
}
