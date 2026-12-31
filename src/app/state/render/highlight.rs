// SPDX-License-Identifier: GPL-3.0-or-later

//! Selection and search highlight painting on pane surfaces.

use corvnox_kernel::Screen;
use corvnox_render::{CellMetrics, Rgb8, Surface};

use crate::ui::search::SearchState;
use crate::ui::{Color, ScreenSource, Selection, SelectionColors, mix, paint_selection};

/// Search and mouse selection are mutually exclusive. Paint the active pane
/// from the same viewport offset as its cached kernel surface.
#[derive(Clone, Copy)]
pub(super) struct PaneHighlight<'a> {
    pub(super) selection: Selection,
    pub(super) search: Option<&'a SearchState>,
    pub(super) active_colors: SelectionColors,
    pub(super) inactive_colors: SelectionColors,
}

impl PaneHighlight<'_> {
    pub(super) fn paint(
        self,
        surface: &mut Surface,
        metrics: CellMetrics,
        screen: &Screen,
        offset: usize,
    ) {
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

pub(super) fn inactive_search_colors(background: Rgb8, selection: Rgb8) -> SelectionColors {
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
