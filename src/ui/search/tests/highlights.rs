// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::CellPos;

use super::super::highlight::{visible_highlights, visible_range};
use super::super::result::SearchMatch;
use super::super::{SearchDirection, SearchState};

#[test]
fn visible_highlights_clip_and_prioritize_active_over_overlap() {
    let matches = [
        SearchMatch {
            start: (3, 0),
            end: (3, 1),
        },
        SearchMatch {
            start: (3, 1),
            end: (3, 2),
        },
        SearchMatch {
            start: (3, 2),
            end: (3, 3),
        },
        SearchMatch {
            start: (3, 3),
            end: (3, 4),
        },
    ];
    let highlights = visible_highlights(&matches, 1, 3, 1, 5);
    assert_eq!(highlights.len(), 3);
    let colors: Vec<Option<bool>> = (0..5)
        .map(|col| {
            let found: Vec<_> = highlights
                .iter()
                .filter(|hit| hit.selection.contains(CellPos::new(0, col)))
                .collect();
            assert_eq!(found.len(), 1);
            found.first().map(|hit| hit.active)
        })
        .collect();
    assert_eq!(
        colors,
        [
            Some(false),
            Some(true),
            Some(true),
            Some(false),
            Some(false)
        ]
    );
    assert!(visible_highlights(&matches, 1, 4, 1, 5).is_empty());
    assert!(visible_highlights(&matches, 1, 0, 0, 0).is_empty());

    let spanning = SearchMatch {
        start: (2, 4),
        end: (4, 1),
    };
    assert_eq!(visible_range(spanning, 3, 1, 5), Some(0..5));
    assert_eq!(visible_range(spanning, 4, 1, 5), Some(0..2));
    assert_eq!(visible_range(spanning, 2, 1, 5), Some(4..5));
}

#[test]
fn highlights_follow_manual_viewport_offsets_and_invalidation() {
    let mut terminal = Terminal::new(TerminalConfig::new(8, 2));
    terminal.feed_str("old x\r\nmid\r\nnew x");
    let mut state = SearchState::default();
    assert!(state.append("x"));
    assert_eq!(
        state.navigate(terminal.screen(), SearchDirection::Older),
        Some(0)
    );
    let live = state.highlights(terminal.screen(), 0);
    assert_eq!(live.len(), 1);
    assert!(live[0].active);
    assert!(live[0].selection.contains(CellPos::new(1, 4)));
    let old = state.highlights(terminal.screen(), 1);
    assert_eq!(old.len(), 1);
    assert!(!old[0].active);
    assert!(old[0].selection.contains(CellPos::new(0, 4)));
    state.invalidate();
    assert!(state.highlights(terminal.screen(), 1).is_empty());
}
