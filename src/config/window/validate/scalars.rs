// SPDX-License-Identifier: GPL-3.0-or-later

//! Numeric scalar range checks.

use super::super::schema::WindowConfig;
use crate::config::ConfigError;

pub(super) fn validate_base(config: &WindowConfig) -> Result<(), ConfigError> {
    let checks: [(&str, u64, u64, u64); 8] = [
        ("cell_width", config.cell_width.into(), 1, 256),
        ("cell_height", config.cell_height.into(), 1, 256),
        ("padding", config.padding.into(), 0, 1024),
        ("initial_cols", config.initial_cols.into(), 1, 4096),
        ("initial_rows", config.initial_rows.into(), 1, 2048),
        (
            "scrollback_lines",
            config.scrollback_lines as u64,
            0,
            1_000_000,
        ),
        ("ui.tab_bar_height", config.ui.tab_bar_height.into(), 0, 512),
        ("font.size", config.font.size.into(), 6, 128),
    ];
    for (name, value, min, max) in checks {
        if value < min || value > max {
            return Err(ConfigError::new(format!(
                "{name} must be in {min}..={max}, got {value}"
            )));
        }
    }
    Ok(())
}

pub(super) fn validate_dimensions(config: &WindowConfig) -> Result<(), ConfigError> {
    for (name, value, min, max) in [
        ("ui.pane_gap", config.ui.pane_gap, 0, 128),
        ("ui.pane_border", config.ui.pane_border, 0, 64),
        ("ui.focus_border", config.ui.focus_border, 0, 64),
        ("ui.tab_width", config.ui.tab_width, 1, 4096),
        (
            "ui.scrollbar.line_width",
            config.ui.scrollbar.line_width,
            1,
            16,
        ),
        (
            "ui.scrollbar.bar_width",
            config.ui.scrollbar.bar_width,
            3,
            64,
        ),
        ("ui.scrollbar.margin", config.ui.scrollbar.margin, 0, 64),
        (
            "ui.scrollbar.min_thumb",
            config.ui.scrollbar.min_thumb,
            4,
            256,
        ),
        ("ui.tabs.font_size", config.ui.tabs.font_size, 6, 64),
        ("ui.tabs.padding_x", config.ui.tabs.padding_x, 0, 128),
        ("ui.tabs.padding_y", config.ui.tabs.padding_y, 0, 64),
    ] {
        if value < min || value > max {
            return Err(ConfigError::new(format!(
                "{name} must be in {min}..={max}, got {value}"
            )));
        }
    }
    if !config.opacity.is_finite() || !(0.2..=1.0).contains(&config.opacity) {
        return Err(ConfigError::new(format!(
            "opacity must be in 0.2..=1.0, got {}",
            config.opacity
        )));
    }
    if !config.ui.window.opacity.is_finite() || !(0.0..=1.0).contains(&config.ui.window.opacity) {
        return Err(ConfigError::new(format!(
            "ui.window.opacity must be in 0.0..=1.0, got {}",
            config.ui.window.opacity
        )));
    }
    Ok(())
}
