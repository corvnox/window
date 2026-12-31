// SPDX-License-Identifier: GPL-3.0-or-later

//! Accumulated results of one pump pass.

use crate::effects::Event as EffectEvent;
use crate::panes::PaneId;

#[derive(Default)]
pub(super) struct PumpOutcome {
    pub(super) exited_by_tab: Vec<(usize, Vec<PaneId>)>,
    pub(super) changed: bool,
    pub(super) title_changed: bool,
    pub(super) search_changed: bool,
    pub(super) effect_events: Vec<EffectEvent>,
}

impl PumpOutcome {
    pub(super) fn record_exit(&mut self, tab_index: usize, pane: PaneId) {
        match self.exited_by_tab.last_mut() {
            Some((index, panes)) if *index == tab_index => panes.push(pane),
            _ => self.exited_by_tab.push((tab_index, vec![pane])),
        }
    }
}
