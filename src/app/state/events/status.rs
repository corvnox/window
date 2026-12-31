// SPDX-License-Identifier: GPL-3.0-or-later

//! Status bar and accessibility detail composition from tab metadata.

use crate::panes::PaneId;

use super::types::{ProgressState, TabEvents};

/// Status bar segments for the active tab/pane (`cwd`, progress, bell, note).
#[must_use]
pub(crate) fn status_details(meta: &TabEvents, pane: PaneId) -> Vec<String> {
    let mut parts = Vec::new();
    if let Some(events) = meta.pane(pane) {
        if let Some(cwd) = &events.cwd {
            parts.push(format!("cwd {cwd}"));
        }
        if let Some(progress) = events.progress {
            parts.push(progress_label(progress));
        }
    }
    if meta.attention {
        parts.push("bell".to_owned());
    }
    if let Some(note) = &meta.notification {
        parts.push(format!("note: {note}"));
    }
    parts
}

/// Accessibility status suffix including cwd, progress, bell, note and exit code.
#[must_use]
pub(crate) fn a11y_details(meta: &TabEvents, pane: PaneId) -> Option<String> {
    let mut parts = status_details(meta, pane);
    if let Some(mark) = meta.pane(pane).and_then(|events| events.shell_mark)
        && let Some(code) = mark.exit_code
    {
        parts.push(format!("exit {code}"));
    }
    (!parts.is_empty()).then(|| parts.join(" | "))
}

fn progress_label(progress: ProgressState) -> String {
    let state = match progress.state {
        2 => "error",
        3 => "busy",
        4 => "warning",
        _ => "progress",
    };
    match progress.percent {
        Some(percent) => format!("{state} {percent}%"),
        None => state.to_owned(),
    }
}
