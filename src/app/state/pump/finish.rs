// SPDX-License-Identifier: GPL-3.0-or-later

//! Pump post-processing: title/search invalidation, effects, exits and smoke.

use std::time::Instant;

use crate::app::state::AppState;
use crate::error::WindowError;

use super::outcome::PumpOutcome;

impl AppState {
    pub(super) fn finish_pump(&mut self, outcome: PumpOutcome) -> Result<(), WindowError> {
        let PumpOutcome {
            exited_by_tab,
            changed,
            title_changed,
            search_changed,
            effect_events,
        } = outcome;
        if search_changed {
            self.invalidate_search();
        }
        if title_changed {
            self.refresh_title();
            self.ws_maybe_save_restore();
        }
        for event in effect_events {
            self.emit_effect_event(&event);
        }
        for (tab_index, panes) in exited_by_tab.into_iter().rev() {
            let Some(tab) = self.tabs.get(tab_index) else {
                continue;
            };
            let all_exited = !tab.sessions.is_empty()
                && tab
                    .sessions
                    .keys()
                    .all(|pane| panes.iter().any(|exited| exited == pane));
            if all_exited {
                if self.tabs.len() <= 1 {
                    if !self.smoke || self.smoke_seen {
                        self.should_exit = true;
                    }
                } else {
                    self.close_tab_at(tab_index);
                }
            } else {
                for pane in panes {
                    self.close_exited_pane(tab_index, pane)?;
                }
            }
        }
        if self.smoke {
            let seen = {
                let session = self.active_tab().active_session()?;
                let screen = session.pane().screen();
                (0..screen.size().rows).any(|row| screen.row_text(row).contains("window-smoke"))
            };
            if seen {
                self.smoke_seen = true;
            }
        }
        if changed {
            self.last_activity = Some(Instant::now());
        }
        if changed || (self.smoke && self.frames < 2) {
            self.dirty = true;
        }
        Ok(())
    }
}
