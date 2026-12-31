// SPDX-License-Identifier: GPL-3.0-or-later

//! One-tab pump loop over its pane sessions and kernel events.

use super::context::PumpEnv;
use super::dispatch::{TabEventTarget, dispatch_events};
use super::outcome::PumpOutcome;
use crate::app::state::tab::Tab;
use crate::error::WindowError;

#[allow(clippy::too_many_arguments)]
pub(super) fn pump_one_tab(
    tab_index: usize,
    tab: &mut Tab,
    env: &mut PumpEnv<'_>,
    outcome: &mut PumpOutcome,
) -> Result<(), WindowError> {
    let active_pane = tab.layout.active();
    for store in tab.graphics.values_mut() {
        store.set_cell_size(env.cell_width, env.cell_height);
    }
    let tab_id = tab.id;
    let manual_title = tab.manual_title.clone();
    let graphics = &mut tab.graphics;
    let scrollbacks = &mut tab.scrollbacks;
    let dirty_panes = &mut tab.dirty_panes;
    let tab_events = &mut tab.events;
    let title = &mut tab.title;
    let title_from_event = &mut tab.title_from_event;
    for (id, session) in tab.sessions.iter_mut() {
        let report = match session.pump() {
            Ok(report) => report,
            Err(error) => {
                if session.pane().is_eof() || session.pane().exit_info().is_some() {
                    outcome.record_exit(tab_index, *id);
                    outcome.changed = true;
                    continue;
                }
                return Err(error);
            }
        };
        outcome.search_changed |=
            tab_index == env.active_index && *id == active_pane && report.output_bytes > 0;
        if report.output_bytes > 0
            && tab.selection_pane == *id
            && tab.selection.normalized().is_some()
        {
            tab.selection.clear();
            dirty_panes.insert(*id);
        }
        if report.output_bytes > 0 || report.replies_queued > 0 || report.input_bytes_written > 0 {
            dirty_panes.insert(*id);
            outcome.changed = true;
        }
        let kernel_events = session.pane_mut().take_events();
        let mut target = TabEventTarget {
            graphics: &mut *graphics,
            scrollbacks: &mut *scrollbacks,
            dirty_panes: &mut *dirty_panes,
            tab_events: &mut *tab_events,
            title: &mut *title,
            title_from_event: &mut *title_from_event,
        };
        let (graphics_changed, replies) = dispatch_events(
            kernel_events,
            &mut target,
            manual_title.as_deref(),
            tab_id,
            *id,
            session,
            env.clipboard,
            env.window,
            env.clipboard_config,
            env.cell_width,
            env.cell_height,
            env.max_blocks,
            env.workspace,
            outcome,
        );
        let exited = report.exit.is_some() || session.pane().is_eof();
        if exited {
            outcome.record_exit(tab_index, *id);
        } else {
            for reply in replies {
                session.send_protocol_reply(&reply)?;
            }
        }
        if graphics_changed {
            dirty_panes.insert(*id);
            outcome.changed = true;
        }
    }
    Ok(())
}
