// SPDX-License-Identifier: GPL-3.0-or-later

//! Selection copy fallback tests.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::CellPos;

use crate::ui::Selection;

use super::source::copy_source_text;

#[test]
fn copy_uses_selection_when_present_and_falls_back_to_screen() {
    let mut terminal = Terminal::new(TerminalConfig::new(12, 2));
    terminal.feed_str("hello world");
    let screen = terminal.screen();
    assert_eq!(
        copy_source_text(&Selection::new(), screen, 0),
        "hello world\n"
    );
    let mut selection = Selection::new();
    selection.begin(CellPos::new(0, 6));
    selection.update(CellPos::new(0, 10));
    selection.finish();
    assert_eq!(copy_source_text(&selection, screen, 0), "world");
}

#[test]
fn copy_without_selection_uses_visible_history_not_live_bottom() {
    let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
    terminal.feed_str("first\r\nsecond\r\nthird");
    assert_eq!(
        copy_source_text(&Selection::new(), terminal.screen(), 1),
        "first\nsecond"
    );
    assert_eq!(
        copy_source_text(&Selection::new(), terminal.screen(), 0),
        "second\nthird"
    );
}
