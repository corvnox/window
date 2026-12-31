// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard copy-mode pure selection model.

mod handle;
mod state;
mod types;

#[cfg(test)]
mod tests;

pub use state::CopyMode;
pub use types::{CopyKey, CopyOutcome, CopyPoint, CopySelection};
