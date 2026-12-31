// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};

use super::super::{MAX_QUERY_BYTES, SearchDirection, SearchOption, SearchState};

#[test]
fn search_state_navigates_and_invalidates() {
    let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
    terminal.feed_str("foo\r\nfoo");

    let mut state = SearchState::default();
    assert!(state.append("foo"));
    assert_eq!(state.status(), "Enter to search");

    assert!(
        state
            .navigate(terminal.screen(), SearchDirection::Older,)
            .is_some()
    );

    assert_eq!(state.status(), "2/2");

    let _ = state.navigate(terminal.screen(), SearchDirection::Older);
    assert_eq!(state.status(), "1/2");

    let _ = state.navigate(terminal.screen(), SearchDirection::Newer);
    assert_eq!(state.status(), "2/2");

    assert!(state.backspace());
    assert_eq!(state.query(), "fo");
    assert_eq!(state.status(), "Enter to search");
}

#[test]
fn search_state_rejects_invalid_input() {
    let mut state = SearchState::default();

    assert!(!state.append("\n"));
    assert!(!state.append(&"x".repeat(MAX_QUERY_BYTES + 1)));
    assert!(state.append("España"));
    assert_eq!(state.query(), "España");
    assert!(state.backspace());
    assert_eq!(state.query(), "Españ");
}

#[test]
fn search_invalidation_drops_old_coordinates_after_output() {
    let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
    terminal.feed_str("old hit\r\nnew hit");
    let mut search = SearchState::default();
    assert!(search.append("hit"));
    let _ = search.navigate(terminal.screen(), SearchDirection::Older);
    terminal.feed_str("\r\nthird hit");
    search.invalidate();
    assert_eq!(search.status(), "Enter to search");
    let _ = search.navigate(terminal.screen(), SearchDirection::Older);
    assert_eq!(search.status(), "3/3");
}

#[test]
fn toggles_and_clear_invalidate_cached_matches() {
    let mut terminal = Terminal::new(TerminalConfig::new(15, 2));
    terminal.feed_str("A a");
    let mut state = SearchState::default();
    assert!(state.append("a"));
    let _ = state.navigate(terminal.screen(), SearchDirection::Older);
    assert_eq!(state.status(), "1/1");
    state.toggle(SearchOption::CaseSensitive);
    assert!(!state.options().case_sensitive);
    assert!(state.highlights(terminal.screen(), 0).is_empty());
    let _ = state.navigate(terminal.screen(), SearchDirection::Older);
    assert_eq!(state.status(), "2/2");
    state.toggle(SearchOption::WholeWord);
    assert!(state.options().whole_word);
    assert_eq!(state.status(), "Enter to search");
    assert!(state.clear_query());
    assert_eq!(state.status(), "Type to search");
    assert!(!state.clear_query());
}
