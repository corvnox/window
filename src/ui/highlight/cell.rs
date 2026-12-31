// SPDX-License-Identifier: GPL-3.0-or-later

//! Single-cell highlight recoloring.

use corvnox_render::{Rgb8, Surface};

use super::colors::SelectionColors;

pub(super) fn paint_cell(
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
