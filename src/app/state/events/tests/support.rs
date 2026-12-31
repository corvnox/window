// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared clipboard configurations and pane ids for event tests.

use crate::config::ClipboardConfig;
use crate::panes::PaneId;

pub(super) fn pane(n: u64) -> PaneId {
    PaneId::new(n)
}

pub(super) fn denied() -> ClipboardConfig {
    ClipboardConfig::default()
}

pub(super) fn allowed_write() -> ClipboardConfig {
    ClipboardConfig {
        osc52_write: true,
        osc52_read: false,
        ..ClipboardConfig::default()
    }
}

pub(super) fn allowed_read() -> ClipboardConfig {
    ClipboardConfig {
        osc52_write: false,
        osc52_read: true,
        ..ClipboardConfig::default()
    }
}
