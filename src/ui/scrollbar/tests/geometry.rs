// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{ScrollbarConfig, ScrollbarMode};
use crate::panes::Rect;

use super::super::Scrollbar;
use super::fixtures::{bar, config};

#[test]
fn thumb_tracks_history_endpoints() {
    let oldest = bar(100);
    let live = bar(0);
    assert_eq!(oldest.thumb_top, oldest.top);
    assert_eq!(live.thumb_top + live.thumb_height, live.top + live.height);
    assert_eq!(live.offset_at(0.0, 0.0), Some(100));
    assert_eq!(live.offset_at(500.0, 0.0), Some(0));
}

#[test]
fn pressing_thumb_preserves_exact_offset() {
    let bar = bar(37);
    let point = (f64::from(bar.x + 3), f64::from(bar.thumb_top + 4));
    assert_eq!(bar.begin_drag(point.0, point.1), Some((4.0, None)));
}

#[test]
fn clicking_track_jumps_and_rejects_outside() {
    let bar = bar(0);
    assert_eq!(bar.begin_drag(0.0, 10.0), None);
    let (_, offset) = bar
        .begin_drag(f64::from(bar.x + 3), f64::from(bar.top))
        .expect("track press");
    assert_eq!(offset, Some(100));
}

#[test]
fn scrollbar_hidden_without_history_space_or_hidden_mode() {
    let rect = Rect::new(0, 0, 480, 300);
    assert!(Scrollbar::new(rect, 24, 0, 0, 1.0, &config(ScrollbarMode::Line)).is_none());
    assert!(
        Scrollbar::new(
            Rect::new(0, 0, 1, 1),
            24,
            100,
            0,
            1.0,
            &config(ScrollbarMode::Line)
        )
        .is_none()
    );
    assert!(Scrollbar::new(rect, 0, 100, 0, 1.0, &config(ScrollbarMode::Line)).is_none());
    assert!(Scrollbar::new(rect, 24, 100, 0, 1.0, &config(ScrollbarMode::Hidden)).is_none());
}

#[test]
fn default_line_is_minimal_with_wider_hit_target() {
    let line = Scrollbar::new(
        Rect::new(100, 50, 480, 300),
        24,
        100,
        0,
        1.0,
        &ScrollbarConfig::default(),
    )
    .expect("line");
    assert!(line.width > line.rail_width);
    assert_eq!(line.rail_width, 2);
    assert_eq!(line.rail_x + line.rail_width, 100 + 480 - 2);
    assert!(
        line.begin_drag(f64::from(line.x + 1), f64::from(line.top))
            .is_some()
    );
}

#[test]
fn custom_geometry_scales_with_scale_and_config() {
    let mut cfg = config(ScrollbarMode::Bar);
    cfg.bar_width = 20;
    cfg.margin = 10;
    cfg.min_thumb = 40;
    let bar = Scrollbar::new(Rect::new(100, 50, 480, 300), 24, 100, 0, 1.0, &cfg).expect("bar");
    assert_eq!(bar.width, 20);
    assert_eq!(bar.rail_x + bar.rail_width, 100 + 480 - 10 - 2);
    assert!(bar.thumb_height >= 40);
}
