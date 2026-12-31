// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout, pane, tab, quake and broadcast feature bounds.

use super::super::super::schema::WindowConfig;
use crate::config::ConfigError;

fn range(name: &str, value: i64, min: i64, max: i64) -> Result<(), ConfigError> {
    if value < min || value > max {
        return Err(ConfigError::new(format!(
            "{name} must be in {min}..={max}, got {value}"
        )));
    }
    Ok(())
}

pub(super) fn validate(config: &WindowConfig) -> Result<(), ConfigError> {
    let step = config.panes.keyboard_step;
    if !step.is_finite() || !(0.01..=0.5).contains(&step) {
        return Err(ConfigError::new(format!(
            "panes.keyboard_step must be in 0.01..=0.5, got {step}"
        )));
    }
    range(
        "panes.divider_hit_px",
        i64::from(config.panes.divider_hit_px),
        1,
        32,
    )?;
    range(
        "panes.max_saved_layouts",
        config.panes.max_saved_layouts as i64,
        1,
        64,
    )?;
    range(
        "panes.max_panes_per_tab",
        config.panes.max_panes_per_tab as i64,
        1,
        64,
    )?;
    range(
        "tabs.max_title_chars",
        config.tabs.max_title_chars as i64,
        1,
        256,
    )?;
    range(
        "tabs.quick_selector_max",
        config.tabs.quick_selector_max as i64,
        1,
        64,
    )?;
    range(
        "quake.width_percent",
        i64::from(config.quake.width_percent),
        30,
        100,
    )?;
    range(
        "quake.height_percent",
        i64::from(config.quake.height_percent),
        20,
        100,
    )?;
    range(
        "broadcast.max_panes",
        config.broadcast.max_panes as i64,
        1,
        32,
    )?;
    range("gallery.max_skins", config.gallery.max_skins as i64, 1, 128)?;
    Ok(())
}
