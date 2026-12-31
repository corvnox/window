// SPDX-License-Identifier: GPL-3.0-or-later

//! Range walking for selection highlights.

use corvnox_render::{CellMetrics, Rgb8, Surface};

use super::super::selection::Selection;
use super::cell::paint_cell;
use super::colors::SelectionColors;

/// Recolors `selection` over `surface` using `metrics` cell geometry.
///
/// The range is clipped to the surface grid using the same row-major rules as
/// [`Selection::text`]. Returns the number of cells repainted; an empty,
/// inactive or out-of-bounds selection returns `0` and leaves pixels untouched.
#[must_use]
pub fn paint_selection(
    surface: &mut Surface,
    metrics: CellMetrics,
    selection: &Selection,
    colors: SelectionColors,
) -> usize {
    let Some((start, end)) = selection.normalized() else {
        return 0;
    };
    let pad = metrics.padding();
    let pad2 = pad.saturating_mul(2);
    let cell_w = metrics.cell_width();
    let cell_h = metrics.cell_height();
    if cell_w == 0 || cell_h == 0 {
        return 0;
    }
    let cols = usize::try_from(surface.width().saturating_sub(pad2) / cell_w).unwrap_or(0);
    let rows = usize::try_from(surface.height().saturating_sub(pad2) / cell_h).unwrap_or(0);
    if cols == 0 || rows == 0 || start.row >= rows {
        return 0;
    }
    let max_row = rows - 1;
    let last_row = end.row.min(max_row);
    let mut painted = 0_usize;
    let mut counts: Vec<(Rgb8, usize)> = Vec::with_capacity(4);
    for row in start.row..=last_row {
        let first_col = if row == start.row {
            start.col.min(cols - 1)
        } else {
            0
        };
        let last_col = if row == last_row && end.row <= max_row {
            end.col.min(cols - 1)
        } else {
            cols - 1
        };
        for col in first_col..=last_col {
            let Ok(col32) = u32::try_from(col) else {
                continue;
            };
            let Ok(row32) = u32::try_from(row) else {
                continue;
            };
            let x0 = pad.saturating_add(col32.saturating_mul(cell_w));
            let y0 = pad.saturating_add(row32.saturating_mul(cell_h));
            if paint_cell(surface, x0, y0, cell_w, cell_h, colors, &mut counts) {
                painted = painted.saturating_add(1);
            }
        }
    }
    painted
}
