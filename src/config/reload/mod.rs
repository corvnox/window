// SPDX-License-Identifier: GPL-3.0-or-later

//! Polling helper for TOML configuration live reload.
//!
//! [`ConfigWatcher`] remembers the metadata fingerprint (existence,
//! modification time and size) of the last configuration it loaded. Each
//! [`ConfigWatcher::poll`] returns:
//!
//! - [`ReloadResult::Unchanged`] when the observed state matches the last
//!   successful poll;
//! - [`ReloadResult::Reloaded`] with the parsed [`WindowConfig`] when a file
//!   appeared, changed or was deleted;
//! - [`ReloadResult::Error`] when an existing file cannot be read or parsed.
//!
//! Missing files and watchers without a path are not errors: they resolve to
//! [`WindowConfig::default`]. On error the watcher keeps the previous
//! fingerprint and never stores a broken config, so callers should keep their
//! last good [`WindowConfig`] and poll again later.

mod event;
mod reloader;
mod result;
mod watcher;

#[cfg(test)]
mod tests;

pub use event::ReloadEvent;
pub use reloader::ConfigReloader;
pub use result::ReloadResult;
pub use watcher::ConfigWatcher;
