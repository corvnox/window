// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-tab pump iteration loop.

use crate::app::state::AppState;
use crate::error::WindowError;

use super::context::PumpEnv;
use super::outcome::PumpOutcome;
use super::tab_loop::pump_one_tab;

impl AppState {
    pub(super) fn pump_tabs(&mut self, outcome: &mut PumpOutcome) -> Result<(), WindowError> {
        let mut env = PumpEnv {
            active_index: self.active,
            clipboard: &mut self.clipboard,
            window: &self.window,
            clipboard_config: self.config.clipboard,
            cell_width: self.metrics.cell_width(),
            cell_height: self.metrics.cell_height(),
            max_blocks: self.config.blocks.max_blocks,
            workspace: &mut self.workspace,
        };
        for (tab_index, tab) in self.tabs.iter_mut().enumerate() {
            pump_one_tab(tab_index, tab, &mut env, outcome)?;
        }
        Ok(())
    }
}
