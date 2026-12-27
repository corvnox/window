// SPDX-License-Identifier: GPL-3.0-or-later

//! Disk-loaded declarative custom skins: TOML schema, bounded directory
//! loader, registry construction and runtime name resolution.
//!
//! User skins live as top-level `*.toml` regular files under
//! `$XDG_CONFIG_HOME/corvnox/skins` (or `$HOME/.config/corvnox/skins`).
//! Built-in skins always seed the registry first; invalid, duplicate,
//! oversized or symlinked entries are skipped with warning strings and never
//! panic. Unknown configured names resolve to built-in `kitty` with a warning.

mod dto;
mod load;
mod resolve;

pub use dto::parse_skin;
pub use load::{
    MAX_SKIN_FILE_BYTES, MAX_SKIN_FILES, build_registry, default_skins_dir, load_default_registry,
    load_registry_from_dir,
};
pub use resolve::{DEFAULT_SKIN_NAME, cycle_skin_name, is_valid_skin_name, resolve_skin};

#[cfg(test)]
mod load_tests;
#[cfg(test)]
mod tests;
