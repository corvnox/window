// SPDX-License-Identifier: GPL-3.0-or-later

//! Unit tests for UI font measuring, cluster shaping, and clipped drawing.

use super::UiFont;
use crate::ui::{Canvas, Color};

#[test]
fn system_ui_font_measures_and_draws_text() {
    let mut font = UiFont::system(13.0, 1.0);
    assert!(font.height() >= 7);
    let width = font.measure("Hello");
    assert!(width > 0);
    let mut canvas = Canvas::new(200, 30);
    let drawn = canvas.text(&mut font, "Hello", 4, 4, Color::rgb(255, 255, 255), 180);
    assert!(drawn > 0);
    let ink = canvas
        .rgba()
        .as_chunks::<4>()
        .0
        .iter()
        .any(|pixel| pixel[3] > 0 && pixel[0] > 0);
    assert!(ink);
    let _ = font.primary_path();
}

#[test]
fn ui_font_uses_full_clusters_and_clips_to_max_width() {
    let mut font = UiFont::system(13.0, 1.0);
    assert_eq!(font.measure(""), 0);
    let combined = font.measure("e\u{0301}");
    assert!(combined > 0);
    assert_eq!(font.measure("ab\ncd"), font.measure("ab"));
    if font.primary_path().is_some() {
        let joined = font.measure("e\u{0301}");
        let single = font.measure("e");
        assert!(
            joined.abs_diff(single) <= 8,
            "combining cluster should stay near one base advance"
        );
    }
    let mut canvas = Canvas::new(16, 20);
    let drawn = canvas.text(&mut font, "Hello", 0, 2, Color::WHITE, 8);
    assert!(drawn <= 12);
    let mut canvas = Canvas::new(64, 30);
    let drawn = canvas.text(&mut font, "e\u{0301}", 4, 4, Color::WHITE, 60);
    assert!(drawn > 0);
    let ink = canvas
        .rgba()
        .as_chunks::<4>()
        .0
        .iter()
        .any(|pixel| pixel[3] > 0);
    assert!(ink);
}
