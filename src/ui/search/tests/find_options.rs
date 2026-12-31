// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};

use super::super::find::find;
use super::super::query::SearchOptions;
use super::fixtures::find_default;

#[test]
fn case_option_preserves_unicode_cell_coordinates() {
    let mut terminal = Terminal::new(TerminalConfig::new(40, 2));
    terminal.feed_str("Été ÉTÉ été");
    assert_eq!(find_default(terminal.screen(), "été").total, 1);

    let options = SearchOptions {
        case_sensitive: false,
        ..SearchOptions::default()
    };
    let found = find(terminal.screen(), "été", options);
    assert_eq!(found.total, 3);
    assert_eq!(found.matches[0].start, (0, 0));
    assert_eq!(found.matches[1].start, (0, 4));
    assert_eq!(found.matches[2].end, (0, 10));
}

#[test]
fn lowercase_expansions_keep_the_original_cell() {
    let mut terminal = Terminal::new(TerminalConfig::new(20, 2));
    terminal.feed_str("İ Σ σ ς");
    let options = SearchOptions {
        case_sensitive: false,
        ..SearchOptions::default()
    };
    let expanded = find(terminal.screen(), "i\u{307}", options);
    assert_eq!(expanded.total, 1);
    assert_eq!(expanded.matches[0].start, (0, 0));
    assert_eq!(expanded.matches[0].end, (0, 0));
    assert_eq!(find(terminal.screen(), "σ", options).total, 3);
}

#[test]
fn whole_words_exclude_letters_numbers_and_underscores() {
    let mut terminal = Terminal::new(TerminalConfig::new(60, 2));
    terminal.feed_str("cat scatter cat_ cat2 cat. _cat cat CAT");
    let words = SearchOptions {
        whole_word: true,
        ..SearchOptions::default()
    };
    assert_eq!(find(terminal.screen(), "cat", words).total, 3);
    let insensitive = SearchOptions {
        case_sensitive: false,
        ..words
    };
    assert_eq!(find(terminal.screen(), "cat", insensitive).total, 4);
}

#[test]
fn whole_word_boundaries_follow_soft_wraps_and_hard_breaks() {
    let mut wrapped = Terminal::new(TerminalConfig::new(4, 4));
    wrapped.feed_str("xx cat catx");
    let options = SearchOptions {
        whole_word: true,
        ..SearchOptions::default()
    };
    let found = find(wrapped.screen(), "cat", options);
    assert_eq!(found.total, 1);
    assert_eq!(found.matches[0].start, (0, 3));
    assert_eq!(found.matches[0].end, (1, 1));
    let mut hard = Terminal::new(TerminalConfig::new(8, 3));
    hard.feed_str("cat\r\ncatx\r\ncat");
    assert_eq!(find(hard.screen(), "cat", options).total, 2);
}

#[test]
fn word_boundaries_keep_combining_marks_and_wide_cells() {
    let mut terminal = Terminal::new(TerminalConfig::new(20, 2));
    terminal.feed_str("e\u{301} 中文 中");
    let options = SearchOptions {
        whole_word: true,
        ..SearchOptions::default()
    };
    assert_eq!(find(terminal.screen(), "e", options).total, 0);
    assert_eq!(find(terminal.screen(), "e\u{301}", options).total, 1);
    let wide = find(terminal.screen(), "中", options);
    assert_eq!(wide.total, 1);
    assert_eq!(wide.matches[0].end.1, wide.matches[0].start.1 + 1);
}
