// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_skins::AccentPosition;

use super::super::{Canvas, Color};
use super::{indicator_metrics, indicator_reserve, paint_active_indicator};

#[test]
fn compact_bottom_line_is_centered_and_compact() {
    let mut canvas = Canvas::new(120, 32);
    canvas.fill_rect(0, 0, 120, 32, Color::BLACK);
    let metrics = indicator_metrics(AccentPosition::Bottom, 1.0);
    paint_active_indicator(
        &mut canvas,
        Color::WHITE,
        AccentPosition::Bottom,
        (10.0, 4.0, 90.0, 24.0),
        1.0,
        metrics,
    );
    let mut lit = Vec::new();
    for y in 0..32 {
        for x in 0..120 {
            if canvas.pixel(x, y) == Some(Color::WHITE) {
                lit.push((x, y));
            }
        }
    }
    assert!(!lit.is_empty());
    assert!(lit.iter().any(|&(_, y)| y >= 24), "line must sit at bottom");
    assert!(
        lit.iter().all(|&(_, y)| y < 28),
        "line must stay inside tab"
    );
    let width =
        lit.iter().map(|&(x, _)| x).max().unwrap() - lit.iter().map(|&(x, _)| x).min().unwrap();
    assert!((20..=30).contains(&width), "compact line width {width}");
}

#[test]
fn line_indicator_reserves_vertical_text_space() {
    assert_eq!(indicator_reserve(AccentPosition::None, 1.0), 0);
    assert_eq!(indicator_reserve(AccentPosition::Dot, 1.0), 0);
    assert_eq!(indicator_reserve(AccentPosition::Bottom, 1.0), 6);
    assert!(indicator_reserve(AccentPosition::Top, 2.0) >= 12);
}

#[test]
fn dot_metric_reserves_title_space() {
    let line = indicator_metrics(AccentPosition::Bottom, 1.0);
    let dot = indicator_metrics(AccentPosition::Dot, 1.0);
    assert_eq!(line.dot_space, 0);
    assert!(dot.dot_space > 0);
    assert!(dot.base_pad + dot.dot_space > line.base_pad);
}
