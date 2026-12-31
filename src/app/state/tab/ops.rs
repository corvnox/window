// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab construction, selection tracking and dirty-surface bookkeeping.

use std::collections::{HashMap, HashSet};

use crate::app::state::events::TabEvents;
use crate::app::state::graphics::new_store;
use crate::error::WindowError;
use crate::panes::{PaneId, PaneLayout};
use crate::session_bridge::SessionBridge;
use crate::ui::{Selection, TabColorOverride};

use super::model::Tab;

impl Tab {
    pub(crate) fn new(tab_id: u64, session: SessionBridge, title: String) -> Self {
        let id = PaneId::new(1);
        let mut sessions = HashMap::new();
        sessions.insert(id, session);
        let mut graphics = HashMap::new();
        graphics.insert(id, new_store());
        Self {
            id: tab_id,
            layout: PaneLayout::new(id),
            sessions,
            next_pane: 2,
            title,
            title_from_event: false,
            manual_title: None,
            pinned: false,
            color_override: TabColorOverride::default(),
            selection: Selection::new(),
            selection_pane: id,
            surfaces: HashMap::new(),
            graphics,
            scrollbacks: HashMap::new(),
            wheel_remainders: HashMap::new(),
            events: TabEvents::default(),
            dirty_panes: HashSet::new(),
            surfaces_dirty: true,
        }
    }

    pub(crate) fn clear_selection(&mut self) {
        if self.selection.normalized().is_some() {
            self.dirty_panes.insert(self.selection_pane);
        }
        self.selection.clear();
        self.selection_pane = self.layout.active();
    }

    pub(crate) fn selection_for(&self, pane: PaneId) -> Selection {
        if self.selection_pane == pane && self.selection.normalized().is_some() {
            self.selection
        } else {
            Selection::new()
        }
    }

    pub(crate) fn active_session(&self) -> Result<&SessionBridge, WindowError> {
        let id = self.layout.active();
        self.sessions
            .get(&id)
            .ok_or_else(|| WindowError::Session(format!("missing pane {id}")))
    }

    pub(crate) fn active_session_mut(&mut self) -> Result<&mut SessionBridge, WindowError> {
        let id = self.layout.active();
        self.sessions
            .get_mut(&id)
            .ok_or_else(|| WindowError::Session(format!("missing pane {id}")))
    }

    pub(crate) fn mark_dirty(&mut self, pane: PaneId) {
        self.dirty_panes.insert(pane);
    }

    pub(crate) fn mark_all_dirty(&mut self) {
        self.surfaces_dirty = true;
        self.dirty_panes.clear();
    }

    pub(crate) fn invalidate_surfaces(&mut self) {
        self.surfaces.clear();
        self.dirty_panes.clear();
        self.surfaces_dirty = true;
    }
}
