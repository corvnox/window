// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::ClipboardConfig;

pub(super) fn allow_all() -> ClipboardConfig {
    ClipboardConfig {
        osc52_write: true,
        osc52_read: false,
        ..ClipboardConfig::default()
    }
}

pub(super) fn allow_read() -> ClipboardConfig {
    ClipboardConfig {
        osc52_write: false,
        osc52_read: true,
        ..ClipboardConfig::default()
    }
}
