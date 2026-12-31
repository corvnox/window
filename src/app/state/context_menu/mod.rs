// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu state and clipboard shortcut preferences for the active pane.
//!
//! Adapted from the `lnn882700-code` window contribution.

mod actions;
mod mouse;
mod state;

pub(crate) use state::ContextMenuState;
