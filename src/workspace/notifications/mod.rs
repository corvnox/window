// SPDX-License-Identifier: GPL-3.0-or-later

//! Unified confirmation and bounded notification center models.

mod center;
mod confirm;
mod confirm_keys;
mod dropped;
mod push;
mod sanitize;
mod summary;

#[cfg(test)]
mod tests;

pub use center::{Notification, NotificationCenter, NotificationKind};
pub use confirm::{ConfirmKind, ConfirmOutcome, ConfirmState};
pub use dropped::{MAX_DROPPED_BYTES, MAX_DROPPED_FILES, format_dropped_files};
