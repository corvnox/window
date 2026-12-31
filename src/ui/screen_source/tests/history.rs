// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::CellPos;

use super::super::ScreenSource;
use crate::ui::{Selection, SelectionSource};

fn terminal(cols: usize, rows: usize, text: &str) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed_str(text);
    terminal
}

#[test]
fn history_and_live_rows_share_renderer_coordinates() {
    let terminal = terminal(8, 2, "first\r\nsecond\r\nthird");
    let source = ScreenSource::with_offset(terminal.screen(), 1);
    assert_eq!(source.cell_text(CellPos::new(0, 0)), Some("f"));
    assert_eq!(source.cell_text(CellPos::new(1, 0)), Some("s"));
    assert_eq!(source.cell_text(CellPos::new(2, 0)), None);
    let mut selected = Selection::new();
    selected.begin(CellPos::new(0, 0));
    selected.update(CellPos::new(1, 5));
    selected.finish();
    assert_eq!(selected.text(&source).as_deref(), Some("first\nsecond"));
}

#[test]
fn copy_joins_soft_wraps_and_expands_wide_endpoints() {
    let wrapped = terminal(4, 3, "abcdef");
    let source = ScreenSource::new(wrapped.screen());
    let mut selected = Selection::new();
    selected.begin(CellPos::new(0, 2));
    selected.update(CellPos::new(1, 1));
    selected.finish();
    assert_eq!(selected.text(&source).as_deref(), Some("cdef"));

    let wide = terminal(4, 1, "a界b");
    let source = ScreenSource::new(wide.screen());
    selected.begin(CellPos::new(0, 2));
    selected.finish();
    assert_eq!(selected.text(&source).as_deref(), Some("界"));
    assert_eq!(
        selected.expanded(&source).normalized(),
        Some((CellPos::new(0, 1), CellPos::new(0, 2)))
    );
}

#[test]
fn alternate_screen_never_exposes_primary_history() {
    let mut terminal = terminal(8, 2, "first\r\nsecond\r\nthird");
    terminal.feed_str("\x1b[?1049hALT");
    let source = ScreenSource::with_offset(terminal.screen(), usize::MAX);
    assert_eq!(source.cell_text(CellPos::new(0, 0)), Some("A"));
}
