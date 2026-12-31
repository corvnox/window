// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};

use super::super::find::find;
use super::super::query::SearchOptions;
use super::super::record::MAX_MATCHES;
use super::fixtures::find_default;

#[test]
fn retains_recent_matches_with_bounded_memory() {
    let mut config = TerminalConfig::new(8, 2);
    config.scrollback_lines = MAX_MATCHES + 10;
    let mut terminal = Terminal::new(config);
    terminal.feed_str(&"x\r\n".repeat(MAX_MATCHES + 3));

    let results = find_default(terminal.screen(), "x");

    assert_eq!(results.total, MAX_MATCHES + 3);
    assert_eq!(results.matches.len(), MAX_MATCHES);
    assert_eq!(results.matches[0].start, (3, 0));
}

#[test]
fn whole_word_search_retains_only_the_bounded_recent_results() {
    let mut config = TerminalConfig::new(8, 2);
    config.scrollback_lines = MAX_MATCHES + 10;
    let mut terminal = Terminal::new(config);
    terminal.feed_str(&"X\r\n".repeat(MAX_MATCHES + 3));
    let options = SearchOptions {
        whole_word: true,
        case_sensitive: false,
    };
    let results = find(terminal.screen(), "x", options);
    assert_eq!(results.total, MAX_MATCHES + 3);
    assert_eq!(results.matches.len(), MAX_MATCHES);
    assert_eq!(results.matches[0].start, (3, 0));
}
