// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::{CellPos, CellSize};

use super::super::ScreenSource;
use crate::ui::{Selection, SelectionSource};

fn terminal(cols: usize, rows: usize, text: &str) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed_str(text);
    terminal
}

#[test]
fn exposes_screen_size_and_cell_text() {
    let terminal = terminal(8, 2, "hello\r\nworld");
    let source = ScreenSource::new(terminal.screen());
    assert_eq!(source.screen().size(), source.size());
    assert_eq!(source.size(), CellSize::new(2, 8));
    assert_eq!(source.cell_text(CellPos::new(0, 0)), Some("h"));
    assert_eq!(source.cell_text(CellPos::new(1, 4)), Some("d"));
    assert_eq!(source.cell_text(CellPos::new(0, 7)), None);
    assert_eq!(source.cell_text(CellPos::new(2, 0)), None);
    assert!(!source.is_continuation(CellPos::new(0, 0)));
}

#[test]
fn extracts_selection_across_rows_and_wide_glyphs() {
    let wide = terminal(4, 1, "a界b");
    let source = ScreenSource::new(wide.screen());
    assert_eq!(source.cell_text(CellPos::new(0, 0)), Some("a"));
    assert_eq!(source.cell_text(CellPos::new(0, 1)), Some("界"));
    assert_eq!(source.cell_text(CellPos::new(0, 2)), None);
    assert!(source.is_continuation(CellPos::new(0, 2)));
    assert_eq!(source.cell_text(CellPos::new(0, 3)), Some("b"));

    let mut selection = Selection::new();
    selection.begin(CellPos::new(0, 0));
    selection.update(CellPos::new(0, 3));
    selection.finish();
    assert_eq!(selection.text(&source).as_deref(), Some("a界b"));

    let rows = terminal(8, 2, "hello\r\nworld");
    let source = ScreenSource::new(rows.screen());
    let mut selection = Selection::new();
    selection.begin(CellPos::new(0, 3));
    selection.update(CellPos::new(1, 2));
    selection.finish();
    assert_eq!(selection.text(&source).as_deref(), Some("lo\nwor"));
}
