// SPDX-License-Identifier: GPL-3.0-or-later

use crate::app::state::paint::Palette;
use crate::ui::{Canvas, Color, UiFont};
use crate::workspace::notifications::{NotificationCenter, NotificationKind};

use super::*;

fn palette() -> Palette {
    Palette {
        fg: Color::rgb(230, 230, 230),
        muted: Color::rgb(150, 150, 150),
        panel: Color::rgb(30, 30, 30),
        recessed: Color::rgb(20, 20, 20),
        accent: Color::rgb(230, 184, 76),
        select: Color::rgb(60, 60, 60),
        shadow: Color::rgb(0, 0, 0),
        hairline: Color::rgb(70, 70, 70),
        chrome_bg: Color::rgb(24, 24, 24),
        light: false,
    }
}

fn fonts() -> (UiFont, UiFont) {
    (UiFont::system(13.0, 1.0), UiFont::system(11.0, 1.0))
}

#[test]
fn paints_confirm_and_notification_panels_on_normal_and_tiny_canvases() {
    let colors = palette();
    let mut center = NotificationCenter::new(4, true, true);
    center.push(NotificationKind::Notification, 1, "hello");
    center.toggle();
    for (width, height) in [(480, 320), (0, 0), (12, 12)] {
        let mut canvas = Canvas::new(width, height);
        let (mut font, mut small) = fonts();
        paint_confirm_overlay(
            &mut canvas,
            &colors,
            &mut font,
            &mut small,
            width,
            height,
            "Open link: https://example.com",
            1.0,
        );
        paint_notifications_overlay(
            &mut canvas,
            &colors,
            &mut font,
            &mut small,
            width,
            height,
            &center,
            1.0,
        );
    }
}
