// SPDX-License-Identifier: GPL-3.0-or-later

//! Pixel-to-cell geometry for the terminal viewport.

use corvnox_render::CellMetrics;
use corvnox_types::CellPos;
use winit::dpi::PhysicalPosition;

/// Pixel-to-cell geometry for the terminal viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseGrid {
    metrics: CellMetrics,
    cols: usize,
    rows: usize,
}

impl MouseGrid {
    /// Creates a grid from cell metrics and a cell count; zero counts are
    /// normalized to one so lookups always clamp to a valid cell.
    #[must_use]
    pub fn new(metrics: CellMetrics, cols: usize, rows: usize) -> Self {
        Self {
            metrics,
            cols: cols.max(1),
            rows: rows.max(1),
        }
    }

    /// Creates a grid from a window pixel size and cell metrics.
    #[must_use]
    pub fn from_window(metrics: CellMetrics, width: u32, height: u32) -> Self {
        let cols = (width / metrics.cell_width()) as usize;
        let rows = (height / metrics.cell_height()) as usize;
        Self::new(metrics, cols, rows)
    }

    /// Converts a window-relative physical position into a clamped, zero-based
    /// cell position and a pixel position relative to the grid area.
    #[must_use]
    pub fn locate(&self, position: PhysicalPosition<f64>) -> (CellPos, (u32, u32)) {
        let metrics = self.metrics;
        let pad = f64::from(metrics.padding());
        let (cw, ch) = (metrics.cell_width(), metrics.cell_height());
        let x = clamp_axis(position.x - pad, grid_extent(self.cols, cw));
        let y = clamp_axis(position.y - pad, grid_extent(self.rows, ch));
        let col = (x / cw).min((self.cols - 1) as u32) as usize;
        let row = (y / ch).min((self.rows - 1) as u32) as usize;
        (CellPos::new(row, col), (x, y))
    }
}

fn grid_extent(cells: usize, cell_size: u32) -> u32 {
    let extent = cells.saturating_mul(cell_size as usize).saturating_sub(1);
    extent.min(u32::MAX as usize) as u32
}

fn clamp_axis(value: f64, max: u32) -> u32 {
    if !value.is_finite() || value <= 0.0 {
        0
    } else {
        value.floor().min(f64::from(max)) as u32
    }
}
