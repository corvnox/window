// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure state for the unsafe-paste confirmation modal.
//!
//! The modal stores the pending clipboard text plus its [`PasteRisk`] and a
//! bounded, control-escaped preview. Confirmation returns the original text to
//! the event loop; cancellation drops it without touching the PTY.

mod preview;
mod state;
#[cfg(test)]
mod tests;

pub use state::PasteConfirmState;
