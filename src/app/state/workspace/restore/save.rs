// SPDX-License-Identifier: GPL-3.0-or-later

//! Session/window metadata snapshot builder and save.

use crate::app::state::AppState;
use crate::workspace::layout::PaneShape;
use crate::workspace::restore::{
    PaneSnapshot, RESTORE_VERSION, RestoreState, TabSnapshot, default_state_path, save_state,
};

impl AppState {
    fn ws_restore_snapshot(&self) -> RestoreState {
        let max_panes = self.config.panes.max_panes_per_tab;
        let tabs = self
            .tabs
            .iter()
            .map(|tab| {
                let layout = PaneShape::from_layout(&tab.layout, max_panes);
                let panes = tab
                    .layout
                    .panes()
                    .map(|pane| PaneSnapshot {
                        cwd: tab.events.pane(pane).and_then(|events| events.cwd.clone()),
                    })
                    .collect();
                TabSnapshot {
                    title: tab.title.clone(),
                    manual_title: tab.manual_title.clone(),
                    pinned: tab.pinned,
                    layout,
                    panes,
                }
            })
            .collect();
        RestoreState {
            version: RESTORE_VERSION,
            tabs,
            active_tab: self.active,
        }
    }

    /// Saves bounded tab/pane metadata when restore is enabled.
    pub(crate) fn ws_save_restore(&self) {
        if !self.config.restore.enabled {
            return;
        }
        let Some(path) = default_state_path() else {
            return;
        };
        let state = self.ws_restore_snapshot();
        if let Err(error) = save_state(&path, &state, &self.config.restore) {
            eprintln!("window: could not save session state: {error}");
        }
    }

    /// Saves on change when `[restore].save_on_change` is enabled.
    pub(crate) fn ws_maybe_save_restore(&self) {
        if self.config.restore.save_on_change {
            self.ws_save_restore();
        }
    }
}
