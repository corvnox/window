// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-pane kernel event dispatch with block/notification preprocessing.

use std::collections::{HashMap, HashSet};

use corvnox_graphics::GraphicsStore;
use corvnox_kernel::CoreEvent;
use winit::window::Window;

use crate::app::state::events::TabEvents;
use crate::app::state::workspace::{WorkspaceState, preprocess_event};
use crate::clipboard::Clipboard;
use crate::config::ClipboardConfig;
use crate::panes::PaneId;
use crate::session_bridge::SessionBridge;

use super::event::handle_pane_event;
use super::outcome::PumpOutcome;

pub(super) struct TabEventTarget<'a> {
    pub(super) graphics: &'a mut HashMap<PaneId, GraphicsStore>,
    pub(super) scrollbacks: &'a mut HashMap<PaneId, usize>,
    pub(super) dirty_panes: &'a mut HashSet<PaneId>,
    pub(super) tab_events: &'a mut TabEvents,
    pub(super) title: &'a mut String,
    pub(super) title_from_event: &'a mut bool,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn dispatch_events(
    events: Vec<CoreEvent>,
    target: &mut TabEventTarget<'_>,
    manual_title: Option<&str>,
    tab_id: u64,
    pane: PaneId,
    session: &SessionBridge,
    clipboard: &mut Clipboard,
    window: &Window,
    clipboard_config: ClipboardConfig,
    cell_width: u32,
    cell_height: u32,
    max_blocks: usize,
    workspace: &mut WorkspaceState,
    outcome: &mut PumpOutcome,
) -> (bool, Vec<Vec<u8>>) {
    let mut graphics_changed = false;
    let mut replies = Vec::new();
    for event in events {
        let screen = session.pane().screen();
        preprocess_event(
            &event,
            tab_id,
            pane,
            max_blocks,
            screen,
            &mut workspace.blocks,
            &mut workspace.notifications,
        );
        let (changed, event_replies) = handle_pane_event(
            event,
            pane,
            target.graphics,
            target.scrollbacks,
            target.dirty_panes,
            target.tab_events,
            target.title,
            target.title_from_event,
            session,
            clipboard,
            window,
            clipboard_config,
            cell_width,
            cell_height,
            outcome,
        );
        if let Some(title) = manual_title {
            *target.title = title.to_owned();
            *target.title_from_event = true;
        }
        graphics_changed |= changed;
        replies.extend(event_replies);
    }
    (graphics_changed, replies)
}
