// SPDX-License-Identifier: GPL-3.0-or-later

//! Optional out-of-process `corvnox-ssh` helper panel integration.

mod detect;
mod helper;
mod model;
mod ops;
mod run;
mod validate;

#[cfg(test)]
mod tests;

pub use detect::detect_helper;
pub use helper::{connect_args as conn, list_profiles, show_profile};
pub use model::{SshPanel, SshProfile};
