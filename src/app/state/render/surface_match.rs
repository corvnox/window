// SPDX-License-Identifier: GPL-3.0-or-later

//! Surface size matching and parallel render eligibility.

use corvnox_render::{CellMetrics, Surface};

use crate::app::state::Tab;
use crate::panes::PaneId;

pub(super) fn surface_matches(
    surface: &Surface,
    tab: &Tab,
    id: PaneId,
    metrics: CellMetrics,
) -> bool {
    let Some(session) = tab.sessions.get(&id) else {
        return false;
    };
    let size = session.pane().screen().size();
    let Ok(cols) = u32::try_from(size.cols) else {
        return false;
    };
    let Ok(rows) = u32::try_from(size.rows) else {
        return false;
    };
    let pad = metrics.padding().saturating_mul(2);
    let width = cols
        .checked_mul(metrics.cell_width())
        .and_then(|value| value.checked_add(pad));
    let height = rows
        .checked_mul(metrics.cell_height())
        .and_then(|value| value.checked_add(pad));
    width == Some(surface.width()) && height == Some(surface.height())
}

pub(super) fn should_render_in_parallel(
    pane_count: usize,
    dirty_jobs: usize,
    has_glyphs: bool,
) -> bool {
    !has_glyphs && pane_count > 1 && dirty_jobs > 1
}
