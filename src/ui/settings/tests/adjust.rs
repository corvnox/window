// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::WindowConfig;

use super::super::SettingsField;
use super::fixtures::{BOUNDS, opened, select};

#[test]
fn adjust_clamps_every_numeric_field_to_config_bounds() {
    for (field, min, max) in BOUNDS {
        let mut state = opened(&WindowConfig::default());
        select(&mut state, field);
        state.adjust(i32::MAX);
        assert_eq!(state.value_label(), max, "{field:?} max");
        state.increment();
        assert_eq!(state.value_label(), max, "{field:?} increment at max");
        state.adjust(i32::MIN);
        assert_eq!(state.value_label(), min, "{field:?} min");
        state.decrement();
        assert_eq!(state.value_label(), min, "{field:?} decrement at min");
        state.adjust(1);
        assert_ne!(state.value_label(), min, "{field:?} leaves min");
        state.adjust(-1);
        assert_eq!(state.value_label(), min, "{field:?} returns to min");
        state.next_field();
        assert_eq!(
            state.current_field(),
            SettingsField::ALL[(field as usize + 1) % state.field_count()]
        );
    }
}
