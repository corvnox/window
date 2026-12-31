// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane surface render orchestration and cache updates.

use std::collections::HashSet;

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::panes::PaneId;
use crate::ui::Selection;
use crate::ui::SelectionColors;

use super::highlight::{PaneHighlight, inactive_search_colors};
use super::jobs::collect_dirty_jobs;
use super::pane_item::PaneItem;
use super::parallel::render_parallel;
use super::serial::render_serial;
use super::surface_match::should_render_in_parallel;

impl AppState {
    pub(crate) fn render_pane_surfaces(
        &mut self,
        panes: &[PaneItem],
        selection: Selection,
        cursor_phase: f32,
        force_cursor: bool,
    ) -> Result<HashSet<PaneId>, WindowError> {
        let mut rendered = HashSet::new();
        if panes.is_empty() {
            return Ok(rendered);
        }
        let active_index = self.active;
        let AppState {
            tabs,
            renderer,
            glyphs,
            render_theme,
            metrics,
            ui_theme,
            history_search,
            ..
        } = self;
        let Some(tab) = tabs.get_mut(active_index) else {
            return Ok(rendered);
        };
        let active_id = tab.layout.active();
        let highlight = PaneHighlight {
            selection,
            search: history_search.as_ref(),
            active_colors: SelectionColors {
                background: ui_theme.selection_bg,
                foreground: ui_theme.selection_fg,
            },
            inactive_colors: inactive_search_colors(ui_theme.background, ui_theme.selection_bg),
        };
        let metrics = *metrics;
        let renderer = *renderer;
        let theme = *render_theme;
        let jobs = collect_dirty_jobs(tab, panes, metrics, force_cursor);
        if jobs.is_empty() {
            tab.surfaces_dirty = false;
            tab.dirty_panes.clear();
            return Ok(rendered);
        }
        let results = if should_render_in_parallel(panes.len(), jobs.len(), glyphs.is_some()) {
            render_parallel(
                tab,
                &jobs,
                active_id,
                metrics,
                renderer,
                theme,
                highlight,
                cursor_phase,
            )?
        } else {
            render_serial(
                tab,
                &jobs,
                active_id,
                metrics,
                renderer,
                theme,
                highlight,
                glyphs,
                cursor_phase,
            )?
        };
        for (id, surface) in results {
            tab.surfaces.insert(id, surface);
            rendered.insert(id);
        }
        tab.surfaces_dirty = false;
        tab.dirty_panes.clear();
        Ok(rendered)
    }
}
