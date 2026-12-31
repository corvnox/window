// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::{COMMANDS, MAX_QUERY_CHARS, PaletteState};
use super::fixtures::{opened, type_query};

#[test]
fn open_close_toggle_and_reset() {
    let mut state = PaletteState::new();
    assert!(!state.is_open());
    state.open();
    assert!(state.is_open());
    type_query(&mut state, "tab");
    assert!(!state.query.is_empty());
    state.close();
    assert!(!state.is_open());
    assert!(state.query.is_empty());
    assert_eq!(state.selected, 0);
    state.toggle();
    assert!(state.is_open());
    assert_eq!(state.filtered().len(), COMMANDS.len());
    state.toggle();
    assert!(!state.is_open());
}

#[test]
fn backspace_clear_and_query_bounds() {
    let mut state = opened();
    type_query(&mut state, "ab\u{7f}\n");
    assert_eq!(state.query, "ab");
    state.backspace();
    assert_eq!(state.query, "a");
    state.backspace();
    state.backspace();
    assert!(state.query.is_empty());
    state.selected = 5;
    state.clear_query();
    assert_eq!(state.selected, 0);
    type_query(&mut state, &"é".repeat(MAX_QUERY_CHARS + 10));
    assert_eq!(state.query.chars().count(), MAX_QUERY_CHARS);
    state.backspace();
    assert_eq!(state.query.chars().count(), MAX_QUERY_CHARS - 1);
    state.query = "a".repeat(MAX_QUERY_CHARS + 20);
    state.selected = 99;
    assert!(state.filtered().is_empty());
    assert_eq!(state.selected_index(), 0);
    assert_eq!(state.selected_action(), None);
    assert!(!state.matches(&COMMANDS[0]));
}
