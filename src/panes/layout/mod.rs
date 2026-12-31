// SPDX-License-Identifier: GPL-3.0-or-later

//! Core pane identifiers, tree nodes, errors and traversal.

mod tree;
mod types;

pub use tree::PaneLayout;
pub use types::{Axis, LayoutNode, PaneError, PaneId};

#[cfg(test)]
mod tests;
