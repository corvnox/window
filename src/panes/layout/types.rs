// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane identifiers, split axes, tree nodes and errors.

use std::fmt;

/// Stable identifier of a pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PaneId(u64);
impl PaneId {
    /// Creates an id from its raw value.
    #[must_use]
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }
    /// Returns the raw id value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}
impl fmt::Display for PaneId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "pane {}", self.0)
    }
}
/// Axis along which a split divides its container.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    /// First child on the left, second on the right; divides width.
    Horizontal,
    /// First child above, second below; divides height.
    Vertical,
}
/// Binary split-pane tree node.
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutNode {
    /// A single pane.
    Leaf(PaneId),
    /// A split of two children; `ratio` is the first child's share.
    Split {
        /// Split direction.
        axis: Axis,
        /// First child share, normalized to `0.1..=0.9`.
        ratio: f32,
        /// First child (left or top).
        first: Box<LayoutNode>,
        /// Second child (right or bottom).
        second: Box<LayoutNode>,
    },
}
/// Error returned by pane tree operations.
#[derive(Clone, Debug, PartialEq)]
pub enum PaneError {
    /// Referenced pane is not in the layout.
    PaneNotFound(PaneId),
    /// Pane id is already present in the layout.
    DuplicatePane(PaneId),
    /// Ratio was non-finite or otherwise invalid.
    InvalidRatio(f32),
    /// Split path did not identify a split node.
    InvalidPath,
}
impl fmt::Display for PaneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PaneNotFound(pane) => write!(f, "{pane} not found"),
            Self::DuplicatePane(pane) => write!(f, "{pane} already exists"),
            Self::InvalidRatio(value) => write!(f, "invalid split ratio {value}"),
            Self::InvalidPath => write!(f, "invalid split path"),
        }
    }
}
impl std::error::Error for PaneError {}
