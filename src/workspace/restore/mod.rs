// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded session/window metadata persistence (no clipboard or secrets).

mod model;
mod paths;
mod sanitize;
mod store;

#[cfg(test)]
mod tests;

pub use model::{PaneSnapshot, RESTORE_VERSION, RestoreState, TabSnapshot};
pub use paths::default_state_path;
pub use sanitize::sanitize_state;
pub use store::{load_state, save_state};
