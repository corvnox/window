// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn copy_mode_moves_extends_copies_and_exits() {
    let mut mode = CopyMode::default();
    assert!(!mode.is_active());
    assert_eq!(mode.handle(CopyKey::CharRight, 5), CopyOutcome::Handled);
    mode.enter(10, 5);
    assert!(mode.is_active());
    assert_eq!(mode.handle(CopyKey::CharRight, 2), CopyOutcome::Handled);
    assert_eq!(mode.handle(CopyKey::PageDown, 2), CopyOutcome::Handled);
    assert_eq!(mode.cursor(), CopyPoint { row: 2, col: 1 });
    assert_eq!(mode.handle(CopyKey::LineEnd, 2), CopyOutcome::Handled);
    assert_eq!(mode.cursor().col, 9);
    assert_eq!(mode.handle(CopyKey::ToggleExtend, 2), CopyOutcome::Handled);
    let selection = mode.selection().expect("selection");
    assert_eq!(selection.start, CopyPoint { row: 2, col: 9 });
    assert_eq!(mode.handle(CopyKey::LineStart, 2), CopyOutcome::Handled);
    let expected = mode.selection().expect("selection moved");
    assert_eq!(expected.end, CopyPoint { row: 2, col: 0 });
    assert_eq!(mode.handle(CopyKey::Copy, 2), CopyOutcome::Copy(expected));
    assert!(!mode.is_active());
    assert_eq!(mode.selection(), None);
}

#[test]
fn copy_mode_clamps_and_exits_without_selection() {
    let mut mode = CopyMode::default();
    mode.enter(3, 2);
    mode.handle(CopyKey::Bottom, 9);
    assert_eq!(mode.cursor(), CopyPoint { row: 1, col: 2 });
    mode.handle(CopyKey::CharRight, 1);
    mode.handle(CopyKey::LineDown, 1);
    assert_eq!(mode.cursor(), CopyPoint { row: 1, col: 2 });
    assert_eq!(mode.handle(CopyKey::Exit, 1), CopyOutcome::Exit);
    assert!(!mode.is_active());
    mode.enter(1, 1);
    assert_eq!(
        mode.handle(CopyKey::Copy, 1),
        CopyOutcome::Copy(CopySelection {
            start: CopyPoint { row: 0, col: 0 },
            end: CopyPoint { row: 0, col: 0 },
        })
    );
}
