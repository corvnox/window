// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane surface rendering tests.

use corvnox_render::{CellMetrics, Rgb8, Surface};

use crate::ui::search::SearchState;
use crate::ui::{Selection, SelectionColors};

use super::highlight::{PaneHighlight, inactive_search_colors};
use super::surface_match::should_render_in_parallel;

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
