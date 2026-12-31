// SPDX-License-Identifier: GPL-3.0-or-later

//! Serializable pane shape model.

use serde::{Deserialize, Serialize};

use crate::panes::{Axis, PaneId, PaneLayout};

/// Serialized split axis token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SplitAxis {
    /// Left/right split.
    Horizontal,
    /// Top/bottom split.
    Vertical,
}

impl From<Axis> for SplitAxis {
    fn from(axis: Axis) -> Self {
        match axis {
            Axis::Horizontal => Self::Horizontal,
            Axis::Vertical => Self::Vertical,
        }
    }
}

impl From<SplitAxis> for Axis {
    fn from(axis: SplitAxis) -> Self {
        match axis {
            SplitAxis::Horizontal => Axis::Horizontal,
            SplitAxis::Vertical => Axis::Vertical,
        }
    }
}

/// Serializable binary pane shape; leaves hold in-order pane ordinals.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum PaneShape {
    /// Leaf referencing a pane ordinal (0-based in-order).
    Leaf(usize),
    /// Split node with clamped ratio.
    Split {
        /// Split direction.
        axis: SplitAxis,
        /// First child share, clamped to `0.1..=0.9`.
        ratio: f32,
        /// First child.
        first: Box<PaneShape>,
        /// Second child.
        second: Box<PaneShape>,
    },
}

impl PaneShape {
    /// Builds a bounded shape from a live layout, returning `None` above limit.
    #[must_use]
    pub fn from_layout(layout: &PaneLayout, max_panes: usize) -> Option<Self> {
        super::convert::from_layout(layout, max_panes)
    }

    /// Number of leaves in the shape.
    #[must_use]
    pub fn pane_count(&self) -> usize {
        super::convert::pane_count(self)
    }

    /// Clamps ratios, rejects duplicate/out-of-order leaves and bounds panes.
    pub fn sanitize(&mut self, max_panes: usize) -> bool {
        super::sanitize::sanitize(self, max_panes)
    }

    /// Rebuilds a live layout mapping shape leaves to `panes` in order.
    #[must_use]
    pub fn to_layout(&self, panes: &[PaneId]) -> Option<PaneLayout> {
        super::convert::to_layout(self, panes)
    }
}
