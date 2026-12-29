// SPDX-License-Identifier: GPL-3.0-or-later

//! Software selection highlight painted over a rendered terminal surface.
//!
//! The renderer crate is read-only from this host's perspective, so selection
//! is applied afterwards through [`Surface::pixel`] and [`Surface::set_pixel`].
//! Each selected cell is classified by its most frequent pixel color: pixels
//! matching that color (the cell background) become the selection background,
//! while other pixels (glyphs, cursors and decorations) become the selection
//! foreground. This keeps selected text visible and works for ANSI-colored
//! cell backgrounds too.

use corvnox_render::{CellMetrics, Rgb8, Surface};

use super::selection::Selection;

/// Background and foreground colors applied to selected cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectionColors {
    /// Fill color for selected cell backgrounds.
    pub background: Rgb8,
    /// Color for selected glyph pixels.
    pub foreground: Rgb8,
}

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

fn paint_cell(
    surface: &mut Surface,
    x0: u32,
    y0: u32,
    cell_w: u32,
    cell_h: u32,
    colors: SelectionColors,
    counts: &mut Vec<(Rgb8, usize)>,
) -> bool {
    counts.clear();
    for dy in 0..cell_h {
        for dx in 0..cell_w {
            let Some(pixel) = surface.pixel(x0.saturating_add(dx), y0.saturating_add(dy)) else {
                return false;
            };
            if let Some((_, count)) = counts.iter_mut().find(|(color, _)| *color == pixel) {
                *count = count.saturating_add(1);
            } else if counts.len() < 32 {
                counts.push((pixel, 1));
            }
        }
    }
    let mut dominant = match counts.first() {
        Some((color, _)) => *color,
        None => return false,
    };
    let mut best = 0_usize;
    for &(color, count) in counts.iter() {
        // Strictly greater keeps the first (top-left) color on ties, which is
        // usually the cell background.
        if count > best {
            best = count;
            dominant = color;
        }
    }
    for dy in 0..cell_h {
        for dx in 0..cell_w {
            let x = x0.saturating_add(dx);
            let y = y0.saturating_add(dy);
            let Some(pixel) = surface.pixel(x, y) else {
                return false;
            };
            let target = if pixel == dominant {
                colors.background
            } else {
                colors.foreground
            };
            if !surface.set_pixel(x, y, target) {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use corvnox_types::CellPos;

    use super::*;

    const BG: Rgb8 = Rgb8::new(10, 10, 10);
    const FG: Rgb8 = Rgb8::new(200, 200, 200);
    const CELL_BG: Rgb8 = Rgb8::new(20, 40, 60);
    const CELL_FG: Rgb8 = Rgb8::new(220, 180, 40);
    const SEL_BG: Rgb8 = Rgb8::new(0, 80, 160);
    const SEL_FG: Rgb8 = Rgb8::new(255, 255, 255);

    fn surface() -> (Surface, CellMetrics) {
        let metrics = CellMetrics::new(4, 6, 1).expect("metrics");
        let width = 4 * 4 + 2;
        let height = 2 * 6 + 2;
        (Surface::new(width, height, BG).expect("surface"), metrics)
    }

    fn fill_cell(surface: &mut Surface, col: u32, row: u32, fill: Rgb8, glyph: Rgb8) {
        let x0 = 1 + col * 4;
        let y0 = 1 + row * 6;
        for dy in 0..6 {
            for dx in 0..4 {
                assert!(surface.set_pixel(x0 + dx, y0 + dy, fill));
            }
        }
        assert!(surface.set_pixel(x0 + 1, y0 + 2, glyph));
    }

    #[test]
    fn paints_selected_cells_with_both_colors_and_leaves_others() {
        let (mut surface, metrics) = surface();
        fill_cell(&mut surface, 0, 0, BG, FG);
        fill_cell(&mut surface, 1, 0, CELL_BG, CELL_FG);
        fill_cell(&mut surface, 2, 0, BG, FG);
        let mut selection = Selection::new();
        selection.begin(CellPos::new(0, 0));
        selection.update(CellPos::new(0, 1));
        selection.finish();
        let colors = SelectionColors {
            background: SEL_BG,
            foreground: SEL_FG,
        };
        assert_eq!(
            paint_selection(&mut surface, metrics, &selection, colors),
            2
        );
        // Cell (0,0): background pixel and glyph pixel are recolored.
        assert_eq!(surface.pixel(1, 1), Some(SEL_BG));
        assert_eq!(surface.pixel(2, 3), Some(SEL_FG));
        // Cell (0,1): colored ANSI background is detected as dominant.
        assert_eq!(surface.pixel(5, 1), Some(SEL_BG));
        assert_eq!(surface.pixel(6, 3), Some(SEL_FG));
        // Unselected cell and padding stay untouched.
        assert_eq!(surface.pixel(9, 1), Some(BG));
        assert_eq!(surface.pixel(10, 3), Some(FG));
        assert_eq!(surface.pixel(0, 0), Some(BG));
    }

    #[test]
    fn empty_or_out_of_bounds_selection_paints_nothing() {
        let (mut surface, metrics) = surface();
        let original = surface.pixels().to_vec();
        let colors = SelectionColors {
            background: SEL_BG,
            foreground: SEL_FG,
        };
        assert_eq!(
            paint_selection(&mut surface, metrics, &Selection::new(), colors),
            0
        );
        let mut below = Selection::new();
        below.begin(CellPos::new(5, 0));
        below.update(CellPos::new(6, 1));
        below.finish();
        assert_eq!(paint_selection(&mut surface, metrics, &below, colors), 0);
        assert_eq!(surface.pixels(), original.as_slice());

        let mut clipped = Selection::new();
        clipped.begin(CellPos::new(0, 3));
        clipped.update(CellPos::new(9, 9));
        clipped.finish();
        assert_eq!(paint_selection(&mut surface, metrics, &clipped, colors), 5);
    }
}
