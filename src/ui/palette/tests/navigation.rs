// SPDX-License-Identifier: GPL-3.0-or-later

use crate::input::Action;

use super::super::COMMANDS;
use super::fixtures::{labels, opened, type_query};

#[test]
fn navigation_wraps_and_selection_clamps() {
    let mut state = opened();
    assert_eq!(state.selected_index(), 0);
    let last = COMMANDS.len() - 1;
    state.move_previous();
    assert_eq!(state.selected, last);
    state.move_next();
    assert_eq!(state.selected, 0);
    state.selected = last;
    state.move_next();
    assert_eq!(state.selected, 0);

    type_query(&mut state, "zoom");
    assert_eq!(
        labels(&state),
        ["Zoom In", "Zoom Out", "Zoom Reset", "Toggle Pane Zoom"]
    );
    assert_eq!(state.selected, 0);
    state.move_next();
    assert_eq!(state.selected, 1);
    state.move_next();
    assert_eq!(state.selected, 2);
    state.move_next();
    assert_eq!(state.selected, 3);
    state.move_next();
    assert_eq!(state.selected, 0);
    state.move_previous();
    assert_eq!(state.selected, 3);

    state.selected = 999;
    assert_eq!(state.selected_index(), 3);
    assert_eq!(state.selected_action(), Some(Action::TogglePaneZoom));
    state.move_next();
    assert_eq!(state.selected, 0);
    state.selected = usize::MAX;
    assert_eq!(state.selected_index(), 3);
    assert_eq!(state.selected_action(), Some(Action::TogglePaneZoom));
}
