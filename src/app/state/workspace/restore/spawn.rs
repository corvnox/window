// SPDX-License-Identifier: GPL-3.0-or-later

//! Restored PTY spawning with optional saved cwd fallback.

use corvnox_kernel::TerminalColors;

use crate::error::WindowError;
use crate::session_bridge::SessionBridge;

pub(super) fn spawn_restored(
    cols: u16,
    rows: u16,
    scrollback: usize,
    colors: TerminalColors,
    cwd: Option<&str>,
) -> Result<SessionBridge, WindowError> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_owned());
    if let Some(cwd) = cwd
        && let Ok(session) = SessionBridge::spawn_configured(
            cols,
            rows,
            scrollback,
            colors,
            &shell,
            &[],
            Some(cwd),
            &[],
        )
    {
        return Ok(session);
    }
    SessionBridge::spawn_with_colors(cols, rows, scrollback, colors)
}
