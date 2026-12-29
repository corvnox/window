// SPDX-License-Identifier: GPL-3.0-or-later

//! Direct-mode bridge between the window and a real PTY session.

use corvnox_input::{KeyEvent, MouseEvent};
use corvnox_kernel::{TerminalColors, TerminalConfig};
use corvnox_platform::{PtySize, SpawnSpec, UnixBackend};
use corvnox_session::{Pane, PumpReport, SessionHost};

use crate::error::WindowError;

/// Owns the direct one-pane session used by a terminal tab.
pub struct SessionBridge {
    host: SessionHost,
    cols: u16,
    rows: u16,
}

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

    /// Pumps one bounded pass of PTY output/replies and polls child exit.
    pub fn pump(&mut self) -> Result<PumpReport, WindowError> {
        self.host
            .pane_mut()
            .pump()
            .map_err(|error| WindowError::Session(error.to_string()))
    }

    /// Encodes a host key event into PTY input.
    pub fn send_key(&mut self, event: &KeyEvent) -> Result<(), WindowError> {
        self.host
            .pane_mut()
            .send_key(event)
            .map_err(|error| WindowError::Session(error.to_string()))
    }

    /// Encodes a host mouse event; returns whether it was reported.
    pub fn send_mouse(&mut self, event: &MouseEvent) -> Result<bool, WindowError> {
        self.host
            .pane_mut()
            .send_mouse(event)
            .map_err(|error| WindowError::Session(error.to_string()))
    }

    /// Pastes text through the input encoder and PTY queue.
    pub fn send_paste(&mut self, text: &str) -> Result<(), WindowError> {
        self.host
            .pane_mut()
            .send_paste(text)
            .map_err(|error| WindowError::Session(error.to_string()))
    }

    /// Encodes committed IME text.
    pub fn send_ime_commit(&mut self, text: &str) -> Result<(), WindowError> {
        self.host
            .pane_mut()
            .send_ime_commit(text)
            .map_err(|error| WindowError::Session(error.to_string()))
    }

    /// Sends focus in/out through the input encoder.
    pub fn send_focus(&mut self, focused: bool) -> Result<bool, WindowError> {
        self.host
            .pane_mut()
            .send_focus(focused)
            .map_err(|error| WindowError::Session(error.to_string()))
    }

    /// Queues raw protocol reply bytes (e.g. graphics query replies) for the PTY.
    pub fn send_protocol_reply(&mut self, bytes: &[u8]) -> Result<(), WindowError> {
        self.host
            .pane_mut()
            .send_protocol_reply(bytes)
            .map_err(|error| WindowError::Session(error.to_string()))
    }

    /// Resizes PTY and kernel grid when the cell grid changes.
    pub fn resize(&mut self, cols: u16, rows: u16) -> Result<(), WindowError> {
        let cols = cols.max(1);
        let rows = rows.max(1);
        if cols == self.cols && rows == self.rows {
            return Ok(());
        }
        self.host
            .pane_mut()
            .resize(cols, rows)
            .map_err(|error| WindowError::Session(error.to_string()))?;
        self.cols = cols;
        self.rows = rows;
        Ok(())
    }

    /// Read-only pane access for rendering/events.
    #[must_use]
    pub fn pane(&self) -> &Pane {
        self.host.pane()
    }

    /// Mutable pane access.
    pub fn pane_mut(&mut self) -> &mut Pane {
        self.host.pane_mut()
    }

    /// Current terminal grid size.
    #[must_use]
    pub const fn size(&self) -> (u16, u16) {
        (self.cols, self.rows)
    }
}
