// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::COMMANDS;
use super::fixtures::{ALL_ACTIONS, opened};

#[test]
fn every_catalog_command_maps_to_its_action() {
    assert_eq!(COMMANDS.len(), ALL_ACTIONS.len());
    for (index, expected) in ALL_ACTIONS.into_iter().enumerate() {
        assert_eq!(COMMANDS[index].action, expected);
        let mut state = opened();
        state.selected = index;
        assert_eq!(state.selected_command(), Some(COMMANDS[index]));
        assert_eq!(state.selected_action(), Some(expected));
        assert_eq!(state.selected_index(), index);
        for query in [
            COMMANDS[index].label.to_lowercase(),
            COMMANDS[index].name.to_lowercase(),
        ] {
            state.query = query;
            state.selected = 0;
            assert!(
                state.filtered().contains(&COMMANDS[index]),
                "{}",
                COMMANDS[index].name
            );
            assert_eq!(state.selected_action(), Some(expected));
        }
    }
    for (index, command) in COMMANDS.iter().enumerate() {
        assert!(!COMMANDS[..index].iter().any(|c| c.action == command.action));
        assert_eq!(command.action, ALL_ACTIONS[index]);
        assert!(command.matches(&command.label.to_lowercase()));
        assert!(command.matches(command.name));
        assert!(!command.matches("definitely-not-a-command"));
    }
}
