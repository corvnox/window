// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure command palette model: catalog, filtering, wrap navigation and selection.
//!
//! [`COMMANDS`] covers every [`Action`] once with an English label, CamelCase
//! action name and default shortcut; matching is case-insensitive substring
//! search over label and name in catalog order (empty queries match all).

mod catalog;
mod command;
mod query;
mod state;
#[cfg(test)]
mod tests;

pub use catalog::COMMANDS;
pub use command::{Command, MAX_QUERY_CHARS};
pub use state::PaletteState;
