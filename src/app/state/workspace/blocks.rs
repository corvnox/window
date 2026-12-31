// SPDX-License-Identifier: GPL-3.0-or-later

//! Command block history observation wired into the event pump.

use std::collections::HashMap;

use corvnox_kernel::{CoreEvent, Screen, ShellMarkKind};

use crate::panes::PaneId;
use crate::workspace::blocks::{BlockHistory, capture_range, cursor_absolute_line};
use crate::workspace::notifications::{NotificationCenter, NotificationKind};

/// Records one OSC 133 mark into the pane's bounded block history.
pub(super) fn observe_shell_mark(
    blocks: &mut HashMap<(u64, PaneId), BlockHistory>,
    tab_id: u64,
    pane: PaneId,
    max_blocks: usize,
    kind: ShellMarkKind,
    exit_code: Option<i32>,
    screen: &Screen,
) -> bool {
    let line = cursor_absolute_line(screen);
    let history = blocks
        .entry((tab_id, pane))
        .or_insert_with(|| BlockHistory::new(max_blocks));
    history.observe(kind, exit_code, line, |start, end| {
        capture_range(screen, start, end, 32_768)
    })
}

/// Pre-observes shell marks/bells/notifications before kernel event handling.
#[allow(clippy::too_many_arguments)]
pub(crate) fn preprocess_event(
    event: &CoreEvent,
    tab_id: u64,
    pane: PaneId,
    max_blocks: usize,
    screen: &Screen,
    blocks: &mut HashMap<(u64, PaneId), BlockHistory>,
    notifications: &mut NotificationCenter,
) {
    match event {
        CoreEvent::ShellMark { kind, exit_code } => {
            let _ = observe_shell_mark(blocks, tab_id, pane, max_blocks, *kind, *exit_code, screen);
        }
        CoreEvent::Bell => {
            notifications.push(NotificationKind::Bell, tab_id, "bell");
        }
        CoreEvent::Notification(raw) => {
            notifications.push(NotificationKind::Notification, tab_id, raw);
        }
        _ => {}
    }
}
