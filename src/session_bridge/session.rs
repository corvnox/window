// SPDX-License-Identifier: GPL-3.0-or-later

//! Direct one-pane session container.

use corvnox_session::SessionHost;

/// Owns the direct one-pane session used by a terminal tab.
pub struct SessionBridge {
    pub(super) host: SessionHost,
    pub(super) cols: u16,
    pub(super) rows: u16,
}
