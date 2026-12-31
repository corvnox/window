// SPDX-License-Identifier: GPL-3.0-or-later

//! Copy-mode point, selection, key and outcome types.

/// Grid point in copy mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopyPoint {
    /// Row index (0-based).
    pub row: u16,
    /// Column index (0-based).
    pub col: u16,
}

/// Selection endpoints returned for copying.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopySelection {
    /// Anchor/first endpoint.
    pub start: CopyPoint,
    /// Cursor/second endpoint.
    pub end: CopyPoint,
}

/// Copy-mode keyboard action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyKey {
    /// Move one column left.
    CharLeft,
    /// Move one column right.
    CharRight,
    /// Move one row up.
    LineUp,
    /// Move one row down.
    LineDown,
    /// Move one page up.
    PageUp,
    /// Move one page down.
    PageDown,
    /// Move to line start.
    LineStart,
    /// Move to line end.
    LineEnd,
    /// Move to top-left.
    Top,
    /// Move to bottom-right.
    Bottom,
    /// Toggle extending selection from anchor.
    ToggleExtend,
    /// Finish and request copy.
    Copy,
    /// Exit copy mode without copying.
    Exit,
}

/// Result of a copy-mode key handling step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyOutcome {
    /// Mode state changed.
    Handled,
    /// Copy the current selection (or cursor char) and exit.
    Copy(CopySelection),
    /// Mode exited without copy.
    Exit,
}
