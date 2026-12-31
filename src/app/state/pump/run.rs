// SPDX-License-Identifier: GPL-3.0-or-later

//! PTY output pump entry point.

use crate::app::state::AppState;
use crate::error::WindowError;

use super::outcome::PumpOutcome;

impl AppState {
    /// Pumps PTY output through kernel/input for all tabs.
    pub fn pump(&mut self) -> Result<(), WindowError> {
        let mut outcome = PumpOutcome::default();
        self.pump_tabs(&mut outcome)?;
        self.finish_pump(outcome)
    }
}
