// SPDX-License-Identifier: GPL-3.0-or-later

//! Content, persistence and export feature bounds.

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
    range(
        "blocks.max_blocks",
        config.blocks.max_blocks as i64,
        1,
        4096,
    )?;
    range(
        "search.max_matches",
        config.search.max_matches as i64,
        16,
        8192,
    )?;
    range(
        "copy_mode.page_lines",
        i64::from(config.copy_mode.page_lines),
        1,
        200,
    )?;
    range("restore.max_tabs", config.restore.max_tabs as i64, 1, 64)?;
    range(
        "restore.max_panes_per_tab",
        config.restore.max_panes_per_tab as i64,
        1,
        64,
    )?;
    range(
        "notifications.max_items",
        config.notifications.max_items as i64,
        1,
        256,
    )?;
    range(
        "export.max_bytes",
        config.export.max_bytes as i64,
        1024,
        4_194_304,
    )?;
    range("a11y.max_nodes", config.a11y.max_nodes as i64, 1, 4096)?;
    range(
        "motion.scale_percent",
        i64::from(config.motion.scale_percent),
        0,
        100,
    )?;
    range(
        "cursor.blink_period_ms",
        i64::from(config.cursor.blink_period_ms),
        200,
        5000,
    )?;
    Ok(())
}
