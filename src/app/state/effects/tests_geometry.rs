// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor rectangle and UV edge geometry tests.

use corvnox_render::{CellMetrics, Rgb8};
use corvnox_types::CellPos;

use crate::panes::Rect;

use super::geometry::{cursor_cell_rect, rect_to_uv_edges};

fn metrics() -> CellMetrics {
    CellMetrics::new(8, 16, 2).expect("metrics")
}

#[test]
fn cursor_cell_rect_includes_chrome_frame_and_padding() {
    let frame = Rect::new(12, 48, 400, 300);
    let block = cursor_cell_rect(frame, metrics(), 2, 3, 0).expect("block");
    assert_eq!(block, Rect::new(12 + 2 + 24, 48 + 2 + 32, 8, 16));

    let underline = cursor_cell_rect(frame, metrics(), 0, 0, 3).expect("underline");
    assert_eq!(
        underline,
        Rect::new(12 + 2, 48 + 2 + 14, 8, 2),
        "underline sits at the cell bottom"
    );

    let bar = cursor_cell_rect(frame, metrics(), 0, 0, 5).expect("bar");
    assert_eq!(bar, Rect::new(12 + 2, 48 + 2, 2, 16));
}

#[test]
fn cursor_cell_rect_clips_to_frame_and_rejects_off_screen_cells() {
    let frame = Rect::new(10, 20, 20, 20);
    let clipped = cursor_cell_rect(frame, metrics(), 0, 2, 0).expect("clipped");
    assert_eq!(clipped, Rect::new(10 + 2 + 16, 20 + 2, 2, 16));
    assert!(cursor_cell_rect(frame, metrics(), 0, 3, 0).is_none());
    assert!(cursor_cell_rect(Rect::new(0, 0, 0, 10), metrics(), 0, 0, 0).is_none());
    let huge = cursor_cell_rect(frame, metrics(), usize::MAX, usize::MAX, 0);
    assert!(huge.is_none());
}

#[test]
fn rect_to_uv_edges_uses_top_left_origin_and_xyzw_order() {
    let rect = Rect::new(400, 300, 40, 80);
    let edges = rect_to_uv_edges(rect, 800, 600).expect("edges");
    assert!((edges[0] - 0.5).abs() < 1.0e-6, "min_x");
    assert!((edges[1] - 0.55).abs() < 1.0e-6, "max_x");
    assert!((edges[2] - 0.633_333).abs() < 1.0e-5, "max_y");
    assert!((edges[3] - 0.5).abs() < 1.0e-6, "min_y");
    assert!(rect_to_uv_edges(Rect::new(0, 0, 10, 10), 0, 600).is_none());
    assert!(rect_to_uv_edges(Rect::new(0, 0, 0, 10), 800, 600).is_none());
    assert!(rect_to_uv_edges(Rect::new(900, 700, 10, 10), 800, 600).is_none());
}

#[test]
fn cursor_view_position_and_style_feed_rect_conversion() {
    // Pure check mirroring active_cursor_trail_edge: a 800x600 window with
    // a pane inner rect offset by chrome places the cursor cell in UV.
    let inner = Rect::new(10, 40, 780, 550);
    let rect = cursor_cell_rect(inner, metrics(), 2, 3, 0).expect("rect");
    let edges = rect_to_uv_edges(rect, 800, 600).expect("edges");
    assert!((edges[0] - (10.0 + 2.0 + 24.0) / 800.0).abs() < 1.0e-6);
    assert!((edges[1] - (10.0 + 2.0 + 32.0) / 800.0).abs() < 1.0e-6);
    assert!((edges[2] - (40.0 + 2.0 + 32.0 + 16.0) / 600.0).abs() < 1.0e-6);
    assert!((edges[3] - (40.0 + 2.0 + 32.0) / 600.0).abs() < 1.0e-6);
    // CursorView struct sanity used by the app state path.
    let cursor = corvnox_render::CursorView::new(CellPos::new(2, 3), 0, Rgb8::new(1, 2, 3), true);
    assert_eq!(cursor.position, CellPos::new(2, 3));
}
