// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel event dispatch into graphics, viewport, metadata and side effects.

use std::collections::{HashMap, HashSet};

use corvnox_graphics::GraphicsStore;
use corvnox_kernel::{CoreEvent, GraphicsEvent};
use winit::window::{UserAttentionType, Window};

use crate::app::state::events::{self, EventEffect, TabEvents};
use crate::app::state::graphics::{handle_kernel_event, new_store};
use crate::app::state::viewport::adjust_pane_offset;
use crate::clipboard::Clipboard;
use crate::config::ClipboardConfig;
use crate::panes::PaneId;
use crate::session_bridge::SessionBridge;

use super::outcome::PumpOutcome;

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_pane_event(
    event: CoreEvent,
    pane: PaneId,
    graphics: &mut HashMap<PaneId, GraphicsStore>,
    scrollbacks: &mut HashMap<PaneId, usize>,
    dirty_panes: &mut HashSet<PaneId>,
    events_state: &mut TabEvents,
    title: &mut String,
    title_from_event: &mut bool,
    session: &SessionBridge,
    clipboard: &mut Clipboard,
    window: &Window,
    clipboard_config: ClipboardConfig,
    cell_width: u32,
    cell_height: u32,
    outcome: &mut PumpOutcome,
) -> (bool, Vec<Vec<u8>>) {
    let mut graphics_changed = false;
    let mut replies = Vec::new();
    match event {
        CoreEvent::Graphics(event) => {
            let is_clear = matches!(event, GraphicsEvent::Clear);
            let store = graphics.entry(pane).or_insert_with(new_store);
            let event_outcome = handle_kernel_event(store, event, cell_width, cell_height);
            graphics_changed |= event_outcome.changed;
            replies.extend(event_outcome.replies);
            if is_clear && scrollbacks.remove(&pane).is_some() {
                dirty_panes.insert(pane);
                outcome.changed = true;
            }
        }
        CoreEvent::Scroll { delta_rows } => {
            let store = graphics.entry(pane).or_insert_with(new_store);
            graphics_changed |= store.scroll(delta_rows);
            let max = session.pane().terminal().screen().scrollback_len();
            if adjust_pane_offset(scrollbacks, pane, delta_rows, max) {
                dirty_panes.insert(pane);
                outcome.changed = true;
            }
        }
        other => {
            let event_report = events::apply_event(events_state, pane, other, clipboard_config);
            if let Some(new_title) = event_report.title {
                let different = *title != new_title || !*title_from_event;
                *title = new_title;
                *title_from_event = true;
                if different {
                    outcome.title_changed = true;
                    outcome.changed = true;
                }
            }
            if event_report.dirty {
                dirty_panes.insert(pane);
                outcome.changed = true;
            }
            for effect in event_report.effects {
                match effect {
                    EventEffect::WriteClipboard(text) => {
                        if let Err(error) = clipboard.copy_text(&text) {
                            eprintln!("window: OSC 52 write failed: {error}");
                        }
                    }
                    EventEffect::Reply(bytes) => replies.push(bytes),
                    EventEffect::RequestAttention => {
                        window.request_user_attention(Some(UserAttentionType::Informational));
                    }
                    EventEffect::Effects(event) => {
                        outcome.effect_events.push(event);
                    }
                }
            }
        }
    }
    (graphics_changed, replies)
}
