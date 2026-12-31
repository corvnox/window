// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane access and grid size queries.

use corvnox_session::Pane;

use super::session::SessionBridge;

impl SessionBridge {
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
