// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::WindowConfig;

use super::super::{SettingsField, SettingsState};

pub(super) const DEFAULT_VALUES: [&str; 49] = [
    "8", "16", "10", "12", "true", "100%", "native", "berlin", "kitty", "true", "true", "false",
    "false", "false", "120", "36", "10000", "36", "2", "0", "2", "180", "line", "2", "12", "2",
    "24", "13", "14", "5", "true", "true", "true", "false", "false", "false", "true", "true",
    "true", "true", "false", "false", "true", "true", "true", "true", "true", "true", "false",
];

pub(super) const BOUNDS: [(SettingsField, &str, &str); 20] = [
    (SettingsField::CellWidth, "1", "256"),
    (SettingsField::CellHeight, "1", "256"),
    (SettingsField::Padding, "0", "1024"),
    (SettingsField::FontSize, "6", "128"),
    (SettingsField::OpacityPercent, "20%", "100%"),
    (SettingsField::InitialCols, "1", "4096"),
    (SettingsField::InitialRows, "1", "2048"),
    (SettingsField::ScrollbackLines, "0", "1000000"),
    (SettingsField::TabBarHeight, "0", "512"),
    (SettingsField::PaneGap, "0", "128"),
    (SettingsField::PaneBorder, "0", "64"),
    (SettingsField::FocusBorder, "0", "64"),
    (SettingsField::TabWidth, "1", "4096"),
    (SettingsField::ScrollbarLineWidth, "1", "16"),
    (SettingsField::ScrollbarBarWidth, "3", "64"),
    (SettingsField::ScrollbarMargin, "0", "64"),
    (SettingsField::ScrollbarMinThumb, "4", "256"),
    (SettingsField::TabFontSize, "6", "64"),
    (SettingsField::TabPaddingX, "0", "128"),
    (SettingsField::TabPaddingY, "0", "64"),
];

pub(super) fn opened(config: &WindowConfig) -> SettingsState {
    let mut state = SettingsState::default();
    state.open(config);
    state
}

pub(super) fn select(state: &mut SettingsState, field: SettingsField) {
    for _ in 0..state.field_count() {
        if state.current_field() == field {
            return;
        }
        state.next_field();
    }
    panic!("field {field:?} not reachable");
}
