// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::WindowConfig;

use super::super::{SettingsField, SettingsState};
use super::fixtures::{DEFAULT_VALUES, opened};

#[test]
fn defaults_and_field_catalog() {
    let mut state = SettingsState::default();
    assert!(!state.is_open());
    assert_eq!(state.current_field(), SettingsField::CellWidth);
    assert_eq!(state.value_label(), "8");
    assert_eq!(state.draft(), &WindowConfig::default());
    assert_eq!(state.field_count(), 49);
    assert_eq!(SettingsField::ALL.len(), 49);
    state.open(&WindowConfig::default());
    for (index, field) in SettingsField::ALL.into_iter().enumerate() {
        assert_eq!(state.field_at(index), field);
        assert_eq!(state.current_field(), field);
        assert_eq!(state.value_label(), DEFAULT_VALUES[index], "{field:?}");
        assert_eq!(state.value_of(field), DEFAULT_VALUES[index], "{field:?}");
        assert!(!field.label().is_empty());
        assert!(!SettingsField::ALL[..index].contains(&field));
        if index + 1 < state.field_count() {
            state.next_field();
        }
    }
    assert_eq!(state.selected(), 48);
    assert_eq!(state.field_at(999), SettingsField::MotionReduced);
}

#[test]
fn navigation_wraps_and_open_resets_draft() {
    let config = WindowConfig::default();
    let mut state = opened(&config);
    assert!(state.is_open());
    state.next_field();
    assert_eq!(state.current_field(), SettingsField::CellHeight);
    state.previous_field();
    state.previous_field();
    assert_eq!(state.current_field(), SettingsField::MotionReduced);
    state.next_field();
    assert_eq!(state.current_field(), SettingsField::CellWidth);
    state.adjust(5);
    assert_eq!(state.draft().cell_width, 13);
    state.selected = usize::MAX;
    assert_eq!(state.current_field(), SettingsField::MotionReduced);
    state.next_field();
    assert_eq!(state.current_field(), SettingsField::CellWidth);
    state.close();
    assert!(!state.is_open());
    assert_eq!(state.draft(), &config);
    state.adjust(1);
    state.open(&config);
    assert_eq!(state.current_field(), SettingsField::CellWidth);
    assert_eq!(state.draft(), &config);
}
