// SPDX-License-Identifier: GPL-3.0-or-later

//! Split-pane layout tree for the Linux desktop window host.
//!
//! `PaneLayout` owns a binary tree of [`LayoutNode`] leaves and splits. A split
//! divides its container along an [`Axis`]: [`Axis::Horizontal`] places the
//! first child on the left and the second on the right (dividing width), while
//! [`Axis::Vertical`] places the first child above the second (dividing
//! height). Ratios are clamped to `0.1..=0.9`; non-finite ratios are rejected.
//!
//! The tree is never empty: closing the last remaining pane is a no-op. Focus
//! order is the stable in-order leaf traversal. Zoom hides sibling panes
//! logically (via [`PaneLayout::visible_rects`]) and is cleared on split or
//! when the zoomed pane closes.

mod focus;
mod layout;
mod splits;
mod zoom;

pub use layout::{Axis, LayoutNode, PaneError, PaneId, PaneLayout};
pub use splits::{MAX_SPLIT_RATIO, MIN_SPLIT_RATIO, normalize_ratio};
pub use zoom::{MIN_PANE_HEIGHT, MIN_PANE_WIDTH, Rect};
