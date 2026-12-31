// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal overlay controller combining the command palette and settings model.
//!
//! [`OverlayState`] is pure: it turns [`UiKey`] presses into an
//! [`OverlayOutcome`] that the event loop applies (dispatch an action or apply
//! a committed config). Rendering and window effects stay in the app layer.

mod keys;
mod open;
mod outcome;
mod state;
#[cfg(test)]
mod tests;

pub use outcome::OverlayOutcome;
pub use state::OverlayState;
