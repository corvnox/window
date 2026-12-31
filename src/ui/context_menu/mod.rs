// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only context menu geometry and canvas overlay.
//!
//! Adapted from the `lnn882700-code` window contribution.

mod action;
mod colors;
mod layout;
mod model;
mod paint;
mod scale;
#[cfg(test)]
mod tests;

pub use action::ContextMenuAction;
pub use colors::ContextMenuColors;
pub use model::ContextMenu;
