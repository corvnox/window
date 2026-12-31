// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure accessibility tree model for the Linux AT-SPI bridge.
//!
//! [`AccessibilityTree`] is a deterministic snapshot of the window contents:
//! window, tab list, selected tab panel with terminal panes, and status line.
//! It owns strings and geometry only, performs no I/O and can be rebuilt from
//! an [`A11ySnapshot`] on every change. Node ids are derived from structural
//! positions and stay stable across rebuilds of the same snapshot, so an
//! AT-SPI adapter can map them to accessible objects.

mod dump;
mod node;
mod rect;
mod role;
mod snapshot;
mod snapshot_builders;
mod tab;
#[cfg(test)]
mod tests;
mod tree;
mod tree_build;
mod tree_extras;

pub use node::AccessibilityNode;
pub use rect::A11yRect;
pub use role::Role;
pub use snapshot::A11ySnapshot;
pub use tab::A11yTab;
pub use tree::{AccessibilityTree, build};
