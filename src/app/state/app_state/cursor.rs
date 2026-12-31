// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor position storage accessors.

use winit::dpi::PhysicalPosition;

use crate::app::state::AppState;

impl AppState {
    /// Updates the last cursor position.
    pub fn set_cursor(&mut self, position: PhysicalPosition<f64>) {
        self.cursor = position;
    }

    /// Last cursor position in window coordinates.
    #[must_use]
    pub const fn cursor(&self) -> PhysicalPosition<f64> {
        self.cursor
    }
}
