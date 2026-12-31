// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{ScrollbarConfig, ScrollbarMode};
use crate::panes::Rect;

use super::super::Scrollbar;

pub(super) fn config(mode: ScrollbarMode) -> ScrollbarConfig {
    ScrollbarConfig {
        mode,
        ..ScrollbarConfig::default()
    }
}

pub(super) fn bar(offset: usize) -> Scrollbar {
    Scrollbar::new(
        Rect::new(100, 50, 480, 300),
        24,
        100,
        offset,
        1.0,
        &config(ScrollbarMode::Bar),
    )
    .expect("scrollbar")
}
