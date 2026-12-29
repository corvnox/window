// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame composition: cached pane surfaces, chrome layers and presentation.

use std::collections::HashSet;
use std::thread;

use corvnox_kernel::Screen;
use corvnox_render::{CellMetrics, ImageLayer, KernelView, Rgb8, Surface};

use crate::effects::EffectFrame;
use crate::error::WindowError;
use crate::gpu::{FrameLayer, FrameView, ViewId};
use crate::panes::{PaneId, Rect};
use crate::session_bridge::SessionBridge;
use crate::ui::search::SearchState;
use crate::ui::{Color, ScreenSource, Selection, SelectionColors, mix, paint_selection};

use super::graphics::image_layers;
use super::ids::*;
use super::pane_frame::pane_frame;
use super::{AppState, Tab};

pub(super) struct PaneItem {
    pub(super) id: PaneId,
    pub(super) inner: Rect,
    pub(super) active: bool,
}

/// Search and mouse selection are mutually exclusive. Paint the active pane
/// from the same viewport offset as its cached kernel surface.
#[derive(Clone, Copy)]
struct PaneHighlight<'a> {
    selection: Selection,
    search: Option<&'a SearchState>,
    active_colors: SelectionColors,
    inactive_colors: SelectionColors,
}

impl PaneHighlight<'_> {
    fn paint(self, surface: &mut Surface, metrics: CellMetrics, screen: &Screen, offset: usize) {
        if let Some(search) = self.search {
            for hit in search.highlights(screen, offset) {
                let colors = if hit.active {
                    self.active_colors
                } else {
                    self.inactive_colors
                };
                // Match endpoints already include the entire wide cell.
                let _ = paint_selection(surface, metrics, &hit.selection, colors);
            }
        } else if self.selection.normalized().is_some() {
            let selection = self
                .selection
                .expanded(&ScreenSource::with_offset(screen, offset));
            let _ = paint_selection(surface, metrics, &selection, self.active_colors);
        }
    }
}

fn inactive_search_colors(background: Rgb8, selection: Rgb8) -> SelectionColors {
    let background = mix(background, selection, 55);
    let foreground = if Color::from_rgb(background).is_light() {
        Rgb8::new(0, 0, 0)
    } else {
        Rgb8::new(255, 255, 255)
    };
    SelectionColors {
        background,
        foreground,
    }
}

impl AppState {
    /// Renders chrome + all visible panes of the active tab and presents with wgpu.
    pub fn render(&mut self) -> Result<(), WindowError> {
        let options = super::config::render_options(&self.config);
        if self.renderer.options() != options {
            self.renderer.set_options(options);
            self.invalidate_all_panes();
        }
        let size = self.window.inner_size();
        let content = self.chrome.content_rect(size.width, size.height);
        let (active_id, rects, selection) = {
            let tab = self.active_tab();
            let active_id = tab.layout.active();
            (
                active_id,
                tab.layout.visible_rects(content.width, content.height),
                tab.selection_for(active_id),
            )
        };
        let mut panes = Vec::with_capacity(rects.len());
        for (id, layout_rect) in &rects {
            let outer = Rect::new(
                layout_rect.x.saturating_add(content.x),
                layout_rect.y.saturating_add(content.y),
                layout_rect.width,
                layout_rect.height,
            );
            let active = *id == active_id;
            let inner = self.chrome.pane_inner_rect(outer, active);
            let _ = outer;
            panes.push(PaneItem {
                id: *id,
                inner,
                active,
            });
        }
        let rendered = self.render_pane_surfaces(&panes, selection)?;
        let canvas_dirty = self.ensure_chrome_canvas(size.width, size.height, &panes);
        let effect_frame = if self.gpu.has_effects() {
            let (now_ms, now_seconds) = self.effects_now();
            self.update_cursor_trail(now_ms, now_seconds);
            self.build_effect_frame(now_ms, now_seconds)
        } else {
            EffectFrame::default()
        };
        let mut views: Vec<FrameView<'_>> = Vec::with_capacity(panes.len() + 1);
        {
            let tab = &self.tabs[self.active];
            let surfaces = &tab.surfaces;
            for pane in &panes {
                let Some(surface) = surfaces.get(&pane.id) else {
                    continue;
                };
                let frame = pane_frame(pane.inner, surface.width(), surface.height());
                views.push(FrameView {
                    id: pane_surface_view_id(tab.id, pane.id),
                    pixels: surface.pixels(),
                    rgba: Some(surface.rgba()),
                    layer: FrameLayer::Content,
                    width: surface.width(),
                    height: surface.height(),
                    x: frame.x,
                    y: frame.y,
                    w: frame.width,
                    h: frame.height,
                    dirty: rendered.contains(&pane.id),
                });
            }
        }
        if let Some(canvas) = self.chrome_canvas.as_ref() {
            views.push(FrameView {
                id: ViewId::new(VIEW_CHROME_CANVAS),
                pixels: &[],
                rgba: Some(canvas.rgba()),
                layer: FrameLayer::Chrome,
                width: canvas.width(),
                height: canvas.height(),
                x: 0,
                y: 0,
                w: size.width,
                h: size.height,
                dirty: canvas_dirty,
            });
        }
        debug_assert!(
            views
                .iter()
                .all(|view| view.id != ViewId::new(VIEW_WINDOW_BG)),
            "window background is now cleared by the compositor"
        );
        self.gpu.set_background_color(self.ui_theme.background);
        self.gpu.present_views_with_frame(&views, &effect_frame)?;
        self.frames = self.frames.saturating_add(1);
        self.dirty = false;
        if self.smoke && self.frames >= 2 && self.smoke_seen {
            println!("WINDOW_SMOKE_OK frames={}", self.frames);
        }
        Ok(())
    }

    fn render_pane_surfaces(
        &mut self,
        panes: &[PaneItem],
        selection: Selection,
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
        let mut jobs: Vec<PaneId> = Vec::new();
        for pane in panes {
            let missing = !tab.surfaces.contains_key(&pane.id);
            let stale = tab
                .surfaces
                .get(&pane.id)
                .is_some_and(|surface| !surface_matches(surface, tab, pane.id, metrics));
            if tab.surfaces_dirty || tab.dirty_panes.contains(&pane.id) || missing || stale {
                jobs.push(pane.id);
            }
        }
        if jobs.is_empty() {
            tab.surfaces_dirty = false;
            tab.dirty_panes.clear();
            return Ok(rendered);
        }
        let mut results: Vec<(PaneId, Surface)> = Vec::with_capacity(jobs.len());
        let parallel = should_render_in_parallel(panes.len(), jobs.len(), glyphs.is_some());
        if parallel {
            let mut work: Vec<(PaneId, &SessionBridge, usize, Vec<ImageLayer<'_>>)> =
                Vec::with_capacity(jobs.len());
            for id in &jobs {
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
                            .render_frame(&view, theme, layers)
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
        } else {
            for id in &jobs {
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
                let view =
                    KernelView::from_terminal(session.pane().terminal()).with_scroll_offset(offset);
                let mut surface = match glyphs.as_mut() {
                    Some(source) => {
                        renderer.render_frame_with_glyphs(&view, theme, source, &layers)
                    }
                    None => renderer.render_frame(&view, theme, &layers),
                }
                .map_err(|error| WindowError::Render(error.to_string()))?;
                if *id == active_id {
                    highlight.paint(&mut surface, metrics, session.pane().screen(), offset);
                }
                results.push((*id, surface));
            }
        }
        for (id, surface) in results {
            tab.surfaces.insert(id, surface);
            rendered.insert(id);
        }
        tab.surfaces_dirty = false;
        tab.dirty_panes.clear();
        Ok(rendered)
    }
}

fn surface_matches(surface: &Surface, tab: &Tab, id: PaneId, metrics: CellMetrics) -> bool {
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

fn should_render_in_parallel(pane_count: usize, dirty_jobs: usize, has_glyphs: bool) -> bool {
    !has_glyphs && pane_count > 1 && dirty_jobs > 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_rendering_requires_multiple_dirty_panes_without_glyphs() {
        assert!(!should_render_in_parallel(1, 1, false));
        assert!(!should_render_in_parallel(2, 1, false));
        assert!(!should_render_in_parallel(2, 2, true));
        assert!(should_render_in_parallel(2, 2, false));
        assert!(should_render_in_parallel(4, 3, false));
    }
    #[test]
    fn paints_active_and_inactive_search_matches_with_distinct_colors() {
        use crate::ui::search::SearchDirection;
        use corvnox_kernel::{Terminal, TerminalConfig};

        let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
        terminal.feed_str("x x");
        let mut search = SearchState::default();
        assert!(search.append("x"));
        let _ = search.navigate(terminal.screen(), SearchDirection::Older);

        let metrics = CellMetrics::new(4, 6, 1).unwrap();
        let background = Rgb8::new(0, 0, 0);
        let selection = Rgb8::new(255, 160, 240);
        let inactive = inactive_search_colors(background, selection);
        let mut surface = Surface::new(34, 14, background).unwrap();
        let highlight = PaneHighlight {
            selection: Selection::new(),
            search: Some(&search),
            active_colors: SelectionColors {
                background: selection,
                foreground: Rgb8::new(0, 0, 0),
            },
            inactive_colors: inactive,
        };
        highlight.paint(&mut surface, metrics, terminal.screen(), 0);
        assert_eq!(surface.pixel(1, 1), Some(inactive.background));
        assert_eq!(surface.pixel(5, 1), Some(background));
        assert_eq!(surface.pixel(9, 1), Some(selection));
        assert_ne!(inactive.background, selection);
    }
}
