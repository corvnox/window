// SPDX-License-Identifier: GPL-3.0-or-later

//! Atomic TOML persistence for committed window settings.
//!
//! Writes a validated, round-tripped `window.conf` to a sibling temporary file
//! with user-only permissions (on Unix), syncs it and renames it over the
//! destination. Failed writes remove the temporary file and leave the previous
//! file untouched.

mod save;
mod temp;

#[cfg(test)]
mod tests;

pub use save::save_atomic;
