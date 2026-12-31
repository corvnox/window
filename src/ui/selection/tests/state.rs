// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_types::CellPos;

use super::super::Selection;
use super::fixtures::MockSource;

#[test]
fn drag_forward_and_backward_extracts_in_row_major_order() {
    let source = MockSource::rows(&["hello", "world", "tail"]);
    let mut forward = Selection::new();
    forward.begin(CellPos::new(0, 2));
    assert!(forward.is_active());
    forward.update(CellPos::new(2, 1));
    forward.finish();
    assert!(!forward.is_active());
    assert_eq!(
        forward.normalized(),
        Some((CellPos::new(0, 2), CellPos::new(2, 1)))
    );
    assert_eq!(forward.text(&source).as_deref(), Some("llo\nworld\nta"));

    let mut backward = Selection::new();
    backward.begin(CellPos::new(2, 1));
    backward.update(CellPos::new(0, 2));
    backward.finish();
    assert_eq!(backward.normalized(), forward.normalized());
    assert_eq!(backward.text(&source), forward.text(&source));
}

#[test]
fn contains_matches_inclusive_row_major_range() {
    let mut selection = Selection::new();
    selection.begin(CellPos::new(0, 2));
    selection.update(CellPos::new(2, 1));
    assert!(selection.contains(CellPos::new(0, 2)));
    assert!(selection.contains(CellPos::new(0, 4)));
    assert!(selection.contains(CellPos::new(1, 0)));
    assert!(selection.contains(CellPos::new(1, 4)));
    assert!(selection.contains(CellPos::new(2, 1)));
    assert!(!selection.contains(CellPos::new(0, 1)));
    assert!(!selection.contains(CellPos::new(2, 2)));
    assert!(!Selection::new().contains(CellPos::new(0, 0)));
}

#[test]
fn single_cell_and_clear() {
    let source = MockSource::rows(&["abc", "def"]);
    let mut selection = Selection::new();
    selection.begin(CellPos::new(0, 1));
    selection.finish();
    assert_eq!(
        selection.normalized(),
        Some((CellPos::new(0, 1), CellPos::new(0, 1)))
    );
    assert_eq!(selection.text(&source).as_deref(), Some("b"));
    selection.update(CellPos::new(1, 1));
    assert_eq!(selection.normalized().unwrap().0, CellPos::new(0, 1));
    selection.clear();
    assert!(!selection.is_active());
    assert_eq!(selection.normalized(), None);
    assert_eq!(selection.text(&source), None);
}
