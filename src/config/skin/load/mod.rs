// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded loader for the user skins directory and registry builder.

mod dir;
mod file;
mod paths;
mod registry;
mod scan;

pub use dir::load_registry_from_dir;
pub use paths::{MAX_SKIN_FILE_BYTES, MAX_SKIN_FILES, default_skins_dir};
pub use registry::{build_registry, load_default_registry};
