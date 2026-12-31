// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor cell rectangle geometry and UV edge conversion.

use corvnox_render::CellMetrics;

use crate::panes::Rect;

/// Computes the painted cursor rectangle in window pixels for a cell.
///
/// `frame` is the destination rectangle of the pane surface in window pixels
/// (already including chrome, pane, gap and border offsets). The rectangle is
/// clipped to `frame` and `None` is returned when nothing remains visible.
pub(crate) fn cursor_cell_rect(
    frame: Rect,
    metrics: CellMetrics,
    row: usize,
    col: usize,
    style: u8,
) -> Option<Rect> {
    let row = u32::try_from(row).ok()?;
    let col = u32::try_from(col).ok()?;
    let cell_x = col.checked_mul(metrics.cell_width())?;
    let cell_y = row.checked_mul(metrics.cell_height())?;
    let x = frame
        .x
        .checked_add(metrics.padding())?
        .checked_add(cell_x)?;
    let y = frame
        .y
        .checked_add(metrics.padding())?
        .checked_add(cell_y)?;
    let width = metrics.cell_width();
    let height = metrics.cell_height();
    let rect = match style {
        3 | 4 => {
            let line_height = if height > 1 { 2 } else { 1 };
            Rect::new(
                x,
                y.saturating_add(height.saturating_sub(line_height)),
                width,
                line_height,
            )
        }
        5 | 6 => {
            let bar_width = if width >= 4 { 2 } else { 1 };
            Rect::new(x, y, bar_width, height)
        }
        _ => Rect::new(x, y, width, height),
    };
    clip_rect(rect, frame)
}

fn clip_rect(rect: Rect, frame: Rect) -> Option<Rect> {
    let frame_x1 = frame.x.checked_add(frame.width)?;
    let frame_y1 = frame.y.checked_add(frame.height)?;
    let rect_x1 = rect.x.checked_add(rect.width)?;
    let rect_y1 = rect.y.checked_add(rect.height)?;
    let x0 = rect.x.max(frame.x);
    let y0 = rect.y.max(frame.y);
    let x1 = rect_x1.min(frame_x1);
    let y1 = rect_y1.min(frame_y1);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some(Rect::new(x0, y0, x1 - x0, y1 - y0))
}

/// Converts a window-pixel rectangle to UV edges
/// `[min_x, max_x, max_y, min_y]` with a top-left origin.
pub(crate) fn rect_to_uv_edges(
    rect: Rect,
    window_width: u32,
    window_height: u32,
) -> Option<[f32; 4]> {
    if window_width == 0 || window_height == 0 || rect.width == 0 || rect.height == 0 {
        return None;
    }
    let width = f64::from(window_width);
    let height = f64::from(window_height);
    let x0 = (f64::from(rect.x) / width).clamp(0.0, 1.0);
    let x1 = ((f64::from(rect.x) + f64::from(rect.width)) / width).clamp(0.0, 1.0);
    let y0 = (f64::from(rect.y) / height).clamp(0.0, 1.0);
    let y1 = ((f64::from(rect.y) + f64::from(rect.height)) / height).clamp(0.0, 1.0);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some([x0 as f32, x1 as f32, y1 as f32, y0 as f32])
}
