// SPDX-License-Identifier: GPL-3.0-or-later

//! Single-threaded pane surface rendering with optional glyph rasterizer.

use corvnox_render::Theme;
use corvnox_render::{CellMetrics, KernelView, SoftwareRenderer, Surface};

use crate::app::state::Tab;
use crate::app::state::graphics::image_layers;
use crate::error::WindowError;
use crate::fonts_bridge::WindowGlyphs;
use crate::panes::PaneId;

use super::highlight::PaneHighlight;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_serial(
    tab: &Tab,
    jobs: &[PaneId],
    active_id: PaneId,
    metrics: CellMetrics,
    renderer: SoftwareRenderer,
    theme: Theme,
    highlight: PaneHighlight<'_>,
    glyphs: &mut Option<WindowGlyphs>,
    cursor_phase: f32,
) -> Result<Vec<(PaneId, Surface)>, WindowError> {
    let mut results = Vec::with_capacity(jobs.len());
    for id in jobs {
        let session = tab
            .sessions
            .get(id)
            .ok_or_else(|| WindowError::Session(format!("missing pane {id}")))?;
        let max_scroll = session.pane().terminal().screen().scrollback_len();
        let offset = tab.scroll_offset(*id).min(max_scroll);
        let layers = tab
            .graphics
            .get(id)
            .map(|store| image_layers(store, metrics, offset))
            .unwrap_or_default();
        let view = KernelView::from_terminal(session.pane().terminal()).with_scroll_offset(offset);
        let mut surface = match glyphs.as_mut() {
            Some(source) => renderer.render_frame_with_glyphs_animated(
                &view,
                theme,
                source,
                &layers,
                cursor_phase,
            ),
            None => renderer.render_frame_animated(&view, theme, &layers, cursor_phase),
        }
        .map_err(|error| WindowError::Render(error.to_string()))?;
        if *id == active_id {
            highlight.paint(&mut surface, metrics, session.pane().screen(), offset);
        }
        results.push((*id, surface));
    }
    Ok(results)
}
