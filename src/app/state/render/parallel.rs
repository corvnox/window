// SPDX-License-Identifier: GPL-3.0-or-later

//! Parallel pane surface rendering across scoped threads.

use std::thread;

use corvnox_render::Theme;
use corvnox_render::{CellMetrics, KernelView, SoftwareRenderer, Surface};

use crate::app::state::Tab;
use crate::app::state::graphics::image_layers;
use crate::error::WindowError;
use crate::panes::PaneId;

use super::highlight::PaneHighlight;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_parallel(
    tab: &Tab,
    jobs: &[PaneId],
    active_id: PaneId,
    metrics: CellMetrics,
    renderer: SoftwareRenderer,
    theme: Theme,
    highlight: PaneHighlight<'_>,
    cursor_phase: f32,
) -> Result<Vec<(PaneId, Surface)>, WindowError> {
    let mut work = Vec::with_capacity(jobs.len());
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
        work.push((*id, session, offset, layers));
    }
    let mut results = Vec::with_capacity(work.len());
    thread::scope(|scope| -> Result<(), WindowError> {
        let mut handles = Vec::with_capacity(work.len());
        for (id, session, offset, layers) in &work {
            let id = *id;
            let offset = *offset;
            let terminal = session.pane().terminal();
            let view = KernelView::from_terminal(terminal).with_scroll_offset(offset);
            let layers = layers.as_slice();
            handles.push(scope.spawn(move || -> Result<(PaneId, Surface), String> {
                let mut surface = renderer
                    .render_frame_animated(&view, theme, layers, cursor_phase)
                    .map_err(|error| error.to_string())?;
                if id == active_id {
                    highlight.paint(&mut surface, metrics, terminal.screen(), offset);
                }
                Ok((id, surface))
            }));
        }
        for handle in handles {
            match handle.join() {
                Ok(Ok(pair)) => results.push(pair),
                Ok(Err(error)) => return Err(WindowError::Render(error)),
                Err(_) => {
                    return Err(WindowError::Render(
                        "pane render thread panicked".to_owned(),
                    ));
                }
            }
        }
        Ok(())
    })?;
    Ok(results)
}
