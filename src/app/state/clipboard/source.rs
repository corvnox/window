// SPDX-License-Identifier: GPL-3.0-or-later

//! Text extraction from the active selection or visible screen.

use corvnox_kernel::Screen;
use corvnox_types::CellPos;

use crate::ui::{ScreenSource, Selection};

pub(super) fn copy_source_text(selection: &Selection, screen: &Screen, offset: usize) -> String {
    let source = ScreenSource::with_offset(screen, offset);
    selection.text(&source).unwrap_or_else(|| {
        let size = screen.size();
        if size.rows == 0 || size.cols == 0 {
            return String::new();
        }
        let mut visible = Selection::new();
        visible.begin(CellPos::new(0, 0));
        visible.update(CellPos::new(size.rows - 1, size.cols - 1));
        visible.finish();
        visible.text(&source).unwrap_or_default()
    })
}
