// SPDX-License-Identifier: GPL-3.0-or-later

//! Dirty pane job collection for surface re-rendering.

use corvnox_render::CellMetrics;

use crate::app::state::Tab;
use crate::panes::PaneId;

use super::pane_item::PaneItem;
use super::surface_match::surface_matches;

pub(super) fn collect_dirty_jobs(
    tab: &Tab,
    panes: &[PaneItem],
    metrics: CellMetrics,
    force_all: bool,
) -> Vec<PaneId> {
    let mut jobs = Vec::new();
    for pane in panes {
        let missing = !tab.surfaces.contains_key(&pane.id);
        let stale = tab
            .surfaces
            .get(&pane.id)
            .is_some_and(|surface| !surface_matches(surface, tab, pane.id, metrics));
        if force_all || tab.surfaces_dirty || tab.dirty_panes.contains(&pane.id) || missing || stale
        {
            jobs.push(pane.id);
        }
    }
    jobs
}
