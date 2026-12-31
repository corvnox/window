// SPDX-License-Identifier: GPL-3.0-or-later

//! Initial PTY session selection for normal and smoke runs.

use crate::config::WindowConfig;
use crate::error::WindowError;
use crate::session_bridge::SessionBridge;

use super::super::options::AppOptions;

pub(super) fn spawn(
    options: &AppOptions,
    config: &WindowConfig,
    cols: u16,
    rows: u16,
) -> Result<SessionBridge, WindowError> {
    if options.smoke {
        SessionBridge::spawn_command_with_colors(
            cols,
            rows,
            config.scrollback_lines,
            "/bin/sh",
            &["-c", "printf 'window-smoke\\n'; sleep 2"],
            config.theme.terminal_colors(),
        )
    } else {
        SessionBridge::spawn_with_colors(
            cols,
            rows,
            config.scrollback_lines,
            config.theme.terminal_colors(),
        )
    }
}
