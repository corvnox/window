// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in theme presets and token-override resolution.
//!
//! The TOML `[theme]` table first selects a [`ThemePreset`] and then applies
//! any explicitly written color tokens on top. Internally [`ThemeConfig`]
//! always stores resolved `#rrggbb` tokens, so consumers never have to merge
//! presets themselves.

mod ansi;
mod config;
mod deserialize;
mod preset;
mod tokens;

#[cfg(test)]
mod tests;

pub(super) use ansi::ANSI_NAMES;
pub use config::ThemeConfig;
pub use preset::ThemePreset;
