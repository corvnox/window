// SPDX-License-Identifier: GPL-3.0-or-later

//! PTY session spawn with size and color configuration.

use corvnox_kernel::{TerminalColors, TerminalConfig};
use corvnox_platform::{PtySize, SpawnSpec, UnixBackend};
use corvnox_session::SessionHost;

use crate::error::WindowError;

use super::super::session::SessionBridge;

impl SessionBridge {
    /// Spawns the user's shell in a PTY sized to the terminal grid.
    pub fn spawn(cols: u16, rows: u16, scrollback_lines: usize) -> Result<Self, WindowError> {
        Self::spawn_with_colors(cols, rows, scrollback_lines, TerminalColors::default())
    }

    /// Spawns the user's shell with configured initial terminal colors.
    pub fn spawn_with_colors(
        cols: u16,
        rows: u16,
        scrollback_lines: usize,
        colors: TerminalColors,
    ) -> Result<Self, WindowError> {
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_owned());
        Self::spawn_command_with_colors(cols, rows, scrollback_lines, &shell, &[], colors)
    }

    /// Spawns a specific command in a PTY sized to the terminal grid.
    pub fn spawn_command(
        cols: u16,
        rows: u16,
        scrollback_lines: usize,
        program: &str,
        args: &[&str],
    ) -> Result<Self, WindowError> {
        Self::spawn_command_with_colors(
            cols,
            rows,
            scrollback_lines,
            program,
            args,
            TerminalColors::default(),
        )
    }

    /// Spawns a specific command with configured initial terminal colors.
    pub fn spawn_command_with_colors(
        cols: u16,
        rows: u16,
        scrollback_lines: usize,
        program: &str,
        args: &[&str],
        colors: TerminalColors,
    ) -> Result<Self, WindowError> {
        let cols = cols.max(1);
        let rows = rows.max(1);
        let mut spec = SpawnSpec::new(program)
            .env("TERM", "xterm-256color")
            .env("COLORTERM", "truecolor")
            .size(PtySize::new(rows, cols));
        for arg in args {
            spec = spec.arg(*arg);
        }
        let mut config = TerminalConfig::new(usize::from(cols), usize::from(rows));
        config.scrollback_lines = scrollback_lines;
        config.policy.scroll_events = true;
        let host =
            SessionHost::spawn_with_config_and_colors(&UnixBackend::new(), spec, config, colors)
                .map_err(|error| WindowError::Session(error.to_string()))?;
        Ok(Self { host, cols, rows })
    }
}
