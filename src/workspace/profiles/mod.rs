// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal profiles: validation, bounded loading and environment allowlists.

mod env;
mod load;
mod model;
mod paths;
mod validate;

#[cfg(test)]
mod tests;

pub use load::load_profiles;
pub use model::{Profile, Profiles};
pub use paths::default_profiles_dir;
pub use validate::validate_profile;
