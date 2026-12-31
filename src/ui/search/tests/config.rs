// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};

use super::super::{SearchDirection, SearchState};

#[test]
fn configured_defaults_and_match_limit_are_wired() {
    let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
    terminal.feed_str("a\r\na\r\na");
    let mut state = SearchState::with_defaults(false, true, 2);
    assert!(!state.options().case_sensitive);
    assert!(state.options().whole_word);
    assert!(state.append("a"));
    let _ = state.navigate(terminal.screen(), SearchDirection::Older);
    assert_eq!(state.status(), "3/3*");
}
