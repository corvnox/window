// SPDX-License-Identifier: GPL-3.0-or-later

use crate::input::Action;

use super::super::COMMANDS;
use super::fixtures::{labels, opened, type_query};

#[test]
fn typing_filters_by_label_and_action_name() {
    let mut state = opened();
    type_query(&mut state, "tab");
    let tab_labels = labels(&state);
    for expected in [
        "New Tab",
        "Close Tab",
        "Next Tab",
        "Previous Tab",
        "Modules: Tab bar",
    ] {
        assert!(tab_labels.contains(&expected), "missing {expected}");
    }
    assert!(
        state
            .filtered()
            .iter()
            .all(|command| command.matches("tab"))
    );
    assert_eq!(state.selected_action(), Some(Action::NewTab));
    state.clear_query();
    type_query(&mut state, "SCREEN");
    assert_eq!(labels(&state), ["Copy Screen", "Toggle Fullscreen"]);
    state.clear_query();
    type_query(&mut state, "clipboard");
    assert_eq!(labels(&state), ["Paste"]);
    state.clear_query();
    type_query(&mut state, "focusprevious");
    assert_eq!(state.selected_action(), Some(Action::FocusPreviousPane));
    state.clear_query();
    type_query(&mut state, "oom in");
    assert_eq!(labels(&state), ["Zoom In"]);
    state.clear_query();
    type_query(&mut state, "  split  ");
    assert_eq!(
        labels(&state),
        [
            "Split Vertical",
            "Split Horizontal",
            "Resize Pane Left",
            "Resize Pane Right",
            "Resize Pane Up",
            "Resize Pane Down"
        ]
    );
}

#[test]
fn empty_and_no_match_queries() {
    let mut state = opened();
    assert_eq!(state.filtered().len(), COMMANDS.len());
    type_query(&mut state, "   ");
    assert_eq!(state.filtered().len(), COMMANDS.len());
    state.clear_query();
    type_query(&mut state, "no-such-command");
    assert!(state.filtered().is_empty());
    assert!(state.selected_action().is_none());
    assert_eq!(state.selected_index(), 0);
    state.move_next();
    state.move_previous();
    assert_eq!(state.selected, 0);
    assert!(state.selected_action().is_none());
}
