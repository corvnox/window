// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_render::{CellMetrics, Rgb8, Surface};
use corvnox_types::CellPos;

use super::{SelectionColors, paint_selection};
use crate::ui::Selection;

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
