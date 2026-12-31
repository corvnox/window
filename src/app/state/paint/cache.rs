// SPDX-License-Identifier: GPL-3.0-or-later

//! Cached chrome canvas recomposition.

use crate::app::state::AppState;
use crate::app::state::render::PaneItem;

use super::signature::chrome_signature;

impl AppState {
    /// Rebuilds the cached chrome canvas iff the visual chrome state changed.
    /// Returns `true` when a new canvas was produced.
    pub(crate) fn ensure_chrome_canvas(
        &mut self,
        width: u32,
        height: u32,
        panes: &[PaneItem],
    ) -> bool {
        let signature = chrome_signature(self, width, height);
        if self.chrome_canvas.is_some() && self.chrome_canvas_signature == signature {
            return false;
        }
        let canvas = self.render_chrome(width, height, panes);
        self.chrome_canvas = Some(canvas);
        self.chrome_canvas_signature = signature;
        true
    }
}
