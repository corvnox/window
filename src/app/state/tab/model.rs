// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab state fields shared across session pumping, rendering and input.

use std::collections::{HashMap, HashSet};

use corvnox_graphics::GraphicsStore;
use corvnox_render::Surface;

use crate::app::state::events::TabEvents;
use crate::panes::{PaneId, PaneLayout};
use crate::session_bridge::SessionBridge;
use crate::ui::{Selection, TabColorOverride};

pub(crate) struct Tab {
    pub(crate) id: u64,
    pub(crate) layout: PaneLayout,
    pub(crate) sessions: HashMap<PaneId, SessionBridge>,
    pub(crate) next_pane: u64,
    pub(crate) title: String,
    pub(crate) title_from_event: bool,
    pub(crate) manual_title: Option<String>,
    pub(crate) pinned: bool,
    pub(crate) color_override: TabColorOverride,
    pub(crate) selection: Selection,
    pub(crate) selection_pane: PaneId,
    pub(crate) surfaces: HashMap<PaneId, Surface>,
    pub(crate) graphics: HashMap<PaneId, GraphicsStore>,
    pub(crate) scrollbacks: HashMap<PaneId, usize>,
    pub(crate) wheel_remainders: HashMap<PaneId, f64>,
    pub(crate) events: TabEvents,
    pub(crate) dirty_panes: HashSet<PaneId>,
    pub(crate) surfaces_dirty: bool,
}
