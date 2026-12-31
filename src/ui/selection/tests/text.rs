// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_types::{CellPos, CellSize};

use super::super::Selection;
use super::fixtures::MockSource;

#[test]
fn extraction_trims_blanks_keeps_blank_rows_and_skips_continuations() {
    let source = MockSource::rows(&["ab   ", "     ", "c    "]);
    let mut selection = Selection::new();
    selection.begin(CellPos::new(0, 0));
    selection.update(CellPos::new(2, 4));
    assert_eq!(selection.text(&source).as_deref(), Some("ab\n\nc"));

    let wide = MockSource {
        size: CellSize::new(1, 4),
        cells: vec![vec![
            Some("a".to_owned()),
            Some("界".to_owned()),
            None,
            Some("b".to_owned()),
        ]],
        continuations: vec![CellPos::new(0, 2)],
    };
    let mut selection = Selection::new();
    selection.begin(CellPos::new(0, 0));
    selection.update(CellPos::new(0, 3));
    assert_eq!(selection.text(&wide).as_deref(), Some("a界b"));
    // Beginning on a continuation must include the complete wide glyph.
    selection.begin(CellPos::new(0, 2));
    selection.update(CellPos::new(0, 3));
    assert_eq!(selection.text(&wide).as_deref(), Some("界b"));
}

#[test]
fn clamp_and_text_clip_to_grid_bounds() {
    let source = MockSource::rows(&["hello", "world"]);
    let mut selection = Selection::new();
    selection.begin(CellPos::new(0, 2));
    selection.update(CellPos::new(8, 1));
    assert_eq!(selection.text(&source).as_deref(), Some("llo\nworld"));
    selection.begin(CellPos::new(8, 1));
    selection.update(CellPos::new(0, 2));
    assert_eq!(selection.text(&source).as_deref(), Some("llo\nworld"));
    selection.begin(CellPos::new(1, 2));
    selection.update(CellPos::new(8, 1));
    assert_eq!(selection.text(&source).as_deref(), Some("rld"));
    selection.clamp(5, 2);
    assert_eq!(
        selection.normalized(),
        Some((CellPos::new(1, 2), CellPos::new(1, 4)))
    );
    assert_eq!(selection.text(&source).as_deref(), Some("rld"));
    selection.begin(CellPos::new(9, 9));
    selection.update(CellPos::new(20, 20));
    assert_eq!(selection.text(&source), None);
    selection.clamp(0, 2);
    assert_eq!(selection.normalized(), None);
}
