// SPDX-License-Identifier: GPL-3.0-or-later

//! Font zoom level application and resize propagation.

use crate::app::state::AppState;
use crate::error::WindowError;

impl AppState {
    pub(crate) fn set_zoom(&mut self, level: u8) -> Result<(), WindowError> {
        let level = level.min(2);
        if level == self.zoom {
            return Ok(());
        }
        self.zoom = level;
        self.rebuild_fonts();
        self.invalidate_all_panes();
        let size = self.window.inner_size();
        self.resize_all(size.width, size.height)
    }
}
