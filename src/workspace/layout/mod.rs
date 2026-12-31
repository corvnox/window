// SPDX-License-Identifier: GPL-3.0-or-later

//! Serializable pane shape and bounded named saved layouts.

mod shape;
mod store;

#[cfg(test)]
mod tests;

pub use shape::{PaneShape, SplitAxis};
pub use store::{LayoutStore, MAX_LAYOUT_NAME_CHARS, sanitize_layout_name};
