// SPDX-License-Identifier: GPL-3.0-or-later

//! Input forwarding and PTY resizing for the session bridge.

use corvnox_input::{KeyEvent, MouseEvent};
use corvnox_session::PumpReport;

use crate::error::WindowError;

use super::session::SessionBridge;

impl SessionBridge {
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
}
