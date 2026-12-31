// SPDX-License-Identifier: GPL-3.0-or-later

//! Active pane metadata accessors (cwd, progress, marks, links, notes).

use corvnox_kernel::ShellMarkKind;

use crate::app::state::AppState;
use crate::app::state::events::PaneEvents;

impl AppState {
    fn active_pane_events(&self) -> Option<&PaneEvents> {
        let tab = self.active_tab();
        tab.events.pane(tab.layout.active())
    }

    /// Latest sanitized working directory reported by the active pane.
    #[must_use]
    pub fn active_cwd(&self) -> Option<&str> {
        self.active_pane_events()
            .and_then(|events| events.cwd.as_deref())
    }

    /// Active progress report `(state, percent)` for the active pane.
    #[must_use]
    pub fn active_progress(&self) -> Option<(u8, Option<u8>)> {
        self.active_pane_events()
            .and_then(|events| events.progress)
            .map(|progress| (progress.state, progress.percent))
    }

    /// Latest shell mark and exit code for the active pane.
    #[must_use]
    pub fn active_shell_mark(&self) -> Option<(ShellMarkKind, Option<i32>)> {
        self.active_pane_events()
            .and_then(|events| events.shell_mark)
            .map(|mark| (mark.kind, mark.exit_code))
    }

    /// Latest sanitized hyperlink target for the active pane (never auto-opened).
    #[must_use]
    pub fn active_hyperlink(&self) -> Option<&str> {
        self.active_pane_events()
            .and_then(|events| events.hyperlink.as_deref())
    }

    /// Latest bounded notification for the active tab.
    #[must_use]
    pub fn active_notification(&self) -> Option<&str> {
        self.active_tab().events.notification()
    }

    /// Whether the active tab has a pending bell attention indicator.
    #[must_use]
    pub fn attention_requested(&self) -> bool {
        self.active_tab().events.attention()
    }
}
