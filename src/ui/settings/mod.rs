// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure settings modal model backed by [`WindowConfig`]: edits a draft copy
//! one field at a time; numeric and boolean bounds match config validation.

mod access;
mod adjust;
mod adjust_scalar;
mod bounds;
mod catalog;
mod field;
mod labels;
mod skins;
mod state;
#[cfg(test)]
mod tests;
mod toggle;
mod toggle_feature;
mod value;

pub use field::SettingsField;
pub use state::SettingsState;
