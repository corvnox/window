// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only cell grid trait used for text extraction.

use corvnox_types::{CellPos, CellSize};

/// Read-only cell grid used by [`Selection::text`].
///
/// Implementations should mirror the active screen. Blank cells return `None`
/// from [`SelectionSource::cell_text`] (becoming spaces during extraction);
/// continuation cells of wide graphemes are skipped via
/// [`SelectionSource::is_continuation`].
///
/// [`Selection::text`]: super::Selection::text
pub trait SelectionSource {
    /// Grid dimensions in cells.
    fn size(&self) -> CellSize;

    /// Leading text at `pos`, or `None` for a blank or out-of-bounds cell.
    fn cell_text(&self, pos: CellPos) -> Option<&str>;

    /// Whether the row continues on the next visual row (soft wrap).
    fn row_wrapped(&self, row: usize) -> bool {
        let _ = row;
        false
    }

    /// Whether `pos` is the trailing continuation cell of a wide glyph.
    fn is_continuation(&self, pos: CellPos) -> bool {
        let _ = pos;
        false
    }
}
