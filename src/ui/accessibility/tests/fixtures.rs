// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::{A11ySnapshot, A11yTab};

pub(super) fn single_tab_snapshot() -> A11ySnapshot {
    A11ySnapshot::new(
        "Corvnox Terminal",
        vec![A11yTab::new("Tab 1", 1, true)],
        "Ready",
    )
}
