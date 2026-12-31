// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};

use super::super::highlight::visible_range;
use super::super::{MAX_QUERY_BYTES, valid_query};
use super::fixtures::find_default;

#[test]
fn finds_history_and_live_text() {
    let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
    terminal.feed_str("old hit\r\nmiddle\r\nnew hit");

    let results = find_default(terminal.screen(), "hit");

    assert_eq!(results.total, 2);
    assert_eq!(results.matches[0].start, (0, 4));
    assert_eq!(results.matches[1].start, (2, 4));

    let first = results.matches[0].locate(terminal.screen()).unwrap();
    assert_eq!(first, 1);
    assert_eq!(visible_range(results.matches[0], 0, 2, 8), Some(4..7));

    let last = results.matches[1].locate(terminal.screen()).unwrap();
    assert_eq!(last, 0);
    assert_eq!(visible_range(results.matches[1], 1, 2, 8), Some(12..15));
}

#[test]
fn searches_across_soft_wrapped_rows() {
    let mut terminal = Terminal::new(TerminalConfig::new(4, 3));
    terminal.feed_str("abcdef");

    let found = find_default(terminal.screen(), "cde");

    assert_eq!(found.total, 1);
    assert_eq!(found.matches[0].start, (0, 2));
    assert_eq!(found.matches[0].end, (1, 0));
}

#[test]
fn hard_line_breaks_stop_matches() {
    let mut terminal = Terminal::new(TerminalConfig::new(4, 3));
    terminal.feed_str("ab\r\ncd");

    assert_eq!(find_default(terminal.screen(), "bc").total, 0);
}

#[test]
fn unicode_matches_include_wide_cells() {
    let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
    terminal.feed_str("A中B");

    let found = find_default(terminal.screen(), "中");

    assert_eq!(found.total, 1);
    assert_eq!(found.matches[0].start, (0, 1));
    assert_eq!(found.matches[0].end, (0, 2));
}

#[test]
fn finds_overlapping_matches() {
    let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
    terminal.feed_str("aaaaa");

    assert_eq!(find_default(terminal.screen(), "aa").total, 4);
}

#[test]
fn rejects_invalid_queries_and_alternate_screen() {
    let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
    terminal.feed_str("secret");

    assert!(!valid_query(""));
    assert!(!valid_query("a\nb"));
    assert!(!valid_query(&"a".repeat(MAX_QUERY_BYTES + 1)));

    terminal.feed_str("\x1b[?1049hsecret");

    assert_eq!(find_default(terminal.screen(), "secret").total, 0);
}
